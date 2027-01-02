use rusqlite::Error::SqliteFailure;
use rusqlite::ErrorCode::ConstraintViolation;
use rusqlite::{Connection, OptionalExtension, params};
use std::str::FromStr;
use storify_domain::entities::User;
use storify_domain::errors::UserError;
use storify_domain::value_objects::{UserId, UserName};

pub struct SqliteUserRepo {}

impl SqliteUserRepo {
    pub fn get_user_by_id(
        connection: &Connection,
        user_id: &UserId,
    ) -> Result<Option<User>, UserError> {
        let user_row = connection
            .query_row(
                "SELECT user_id, name FROM users WHERE user_id = ?1",
                params![user_id.as_uuid().to_string()],
                |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?)),
            )
            .optional()
            .map_err(|e| UserError::InternalError(e.to_string()))?;

        user_row
            .map(|(stored_id, name)| Self::user_from_row(stored_id, name))
            .transpose()
    }

    pub fn get_all_users(connection: &Connection) -> Result<Vec<User>, UserError> {
        let mut statement = connection
            .prepare("SELECT user_id, name FROM users ORDER BY user_id")
            .map_err(|e| UserError::InternalError(e.to_string()))?;
        let rows = statement
            .query_map([], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
            })
            .map_err(|e| UserError::InternalError(e.to_string()))?;

        rows.map(|row| {
            let (stored_id, name) = row.map_err(|e| UserError::InternalError(e.to_string()))?;
            Self::user_from_row(stored_id, name)
        })
        .collect()
    }

    pub fn save_user(connection: &Connection, user: &User) -> Result<(), UserError> {
        connection
            .execute(
                "INSERT INTO users (user_id, name) VALUES (?1, ?2) \
            ON CONFLICT(user_id) DO UPDATE SET name = excluded.name",
                params![user.id().as_uuid().to_string(), user.name().as_string()],
            )
            .map(|_| ())
            .map_err(|error| match error {
                SqliteFailure(e, _) if e.code == ConstraintViolation => {
                    UserError::UsernameAlreadyTaken(user.name().as_string().to_owned())
                }
                error => UserError::InternalError(error.to_string()),
            })
    }

    fn user_from_row(stored_id: String, name: String) -> Result<User, UserError> {
        let id = UserId::from_str(&stored_id).map_err(|error| {
            UserError::InternalError(format!("Invalid user ID in database: {error}"))
        })?;
        let name =
            UserName::new(name).map_err(|error| UserError::InternalError(error.to_string()))?;

        Ok(User::from((id, name)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn in_memory_connection() -> Connection {
        let connection = Connection::open_in_memory().unwrap();
        connection
            .execute(
                "CREATE TABLE users (
                    user_id TEXT PRIMARY KEY NOT NULL,
                    name TEXT NOT NULL
                )",
                [],
            )
            .unwrap();

        connection
    }

    #[test]
    fn get_user_by_id_returns_user_with_persisted_id_and_name() {
        let connection = in_memory_connection();
        let user = User::new(UserName::new("Ada").unwrap());
        let user_id = user.id();
        SqliteUserRepo::save_user(&connection, &user).unwrap();

        let loaded_user = SqliteUserRepo::get_user_by_id(&connection, &user_id)
            .unwrap()
            .unwrap();

        assert_eq!(loaded_user.id(), user_id);
        assert_eq!(loaded_user.name().as_string(), "Ada");
    }

    #[test]
    fn get_user_by_id_returns_none_when_user_does_not_exist() {
        let connection = in_memory_connection();

        assert!(
            SqliteUserRepo::get_user_by_id(&connection, &UserId::new())
                .unwrap()
                .is_none()
        );
    }

    #[test]
    fn get_all_users_returns_all_persisted_users() {
        let connection = in_memory_connection();
        let first = User::new(UserName::new("Ada").unwrap());
        let second = User::new(UserName::new("Grace").unwrap());
        SqliteUserRepo::save_user(&connection, &first).unwrap();
        SqliteUserRepo::save_user(&connection, &second).unwrap();

        let users = SqliteUserRepo::get_all_users(&connection).unwrap();

        assert_eq!(users.len(), 2);
        assert!(users.iter().any(|user| user.id() == first.id()));
        assert!(users.iter().any(|user| user.id() == second.id()));
    }
}

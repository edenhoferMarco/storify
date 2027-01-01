use rusqlite::{Connection, OptionalExtension, params};
use std::str::FromStr;
use storify_application::persistence_ports::UserRepository;
use storify_domain::entities::User;
use storify_domain::errors::UserError;
use storify_domain::value_objects::{UserId, UserName};

pub struct SqliteUserRepo {
    connection: Connection,
}

impl UserRepository for SqliteUserRepo {
    fn get_user_by_id(&self, user_id: &UserId) -> Result<Option<User>, UserError> {
        let user_row = self
            .connection
            .query_row(
                "SELECT user_id, name FROM users WHERE user_id = ?1",
                params![user_id.as_uuid().to_string()],
                |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?)),
            )
            .optional()
            .map_err(Self::map_sqlite_error)?;

        user_row
            .map(|(stored_id, name)| Self::user_from_row(stored_id, name))
            .transpose()
    }

    fn get_all_users(&self) -> Result<Vec<User>, UserError> {
        let mut statement = self
            .connection
            .prepare("SELECT user_id, name FROM users ORDER BY user_id")
            .map_err(Self::map_sqlite_error)?;
        let rows = statement
            .query_map([], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
            })
            .map_err(Self::map_sqlite_error)?;

        rows.map(|row| {
            let (stored_id, name) = row.map_err(Self::map_sqlite_error)?;
            Self::user_from_row(stored_id, name)
        })
        .collect()
    }

    fn save_user(&self, user: &User) -> Result<(), UserError> {
        Self::save_user(&self.connection, user)
    }
}

impl SqliteUserRepo {
    pub fn new(connection: Connection) -> Self {
        Self { connection }
    }

    fn save_user(connection: &Connection, user: &User) -> Result<(), UserError> {
        connection
            .execute(
                "INSERT INTO users (user_id, name) VALUES (?1, ?2) \
            ON CONFLICT(user_id) DO UPDATE SET name = excluded.name",
                params![user.id().as_uuid().to_string(), user.name().as_string()],
            )
            .map(|_| ())
            .map_err(|error| UserError::InternalError(error.to_string()))
    }

    fn user_from_row(stored_id: String, name: String) -> Result<User, UserError> {
        let id = UserId::from_str(&stored_id).map_err(|error| {
            UserError::InternalError(format!("Invalid user ID in database: {error}"))
        })?;
        let name =
            UserName::new(name).map_err(|error| UserError::InternalError(error.to_string()))?;

        Ok(User::from((id, name)))
    }

    fn map_sqlite_error(error: rusqlite::Error) -> UserError {
        UserError::InternalError(error.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn repository() -> SqliteUserRepo {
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

        SqliteUserRepo::new(connection)
    }

    #[test]
    fn get_user_by_id_returns_user_with_persisted_id_and_name() {
        let repository = repository();
        let user = User::new(UserName::new("Ada").unwrap());
        let user_id = user.id();
        repository.save_user(&user).unwrap();

        let loaded_user = repository.get_user_by_id(&user_id).unwrap().unwrap();

        assert_eq!(loaded_user.id(), user_id);
        assert_eq!(loaded_user.name().as_string(), "Ada");
    }

    #[test]
    fn get_user_by_id_returns_none_when_user_does_not_exist() {
        let repository = repository();

        assert!(repository.get_user_by_id(&UserId::new()).unwrap().is_none());
    }

    #[test]
    fn get_all_users_returns_all_persisted_users() {
        let repository = repository();
        let first = User::new(UserName::new("Ada").unwrap());
        let second = User::new(UserName::new("Grace").unwrap());
        repository.save_user(&first).unwrap();
        repository.save_user(&second).unwrap();

        let users = repository.get_all_users().unwrap();

        assert_eq!(users.len(), 2);
        assert!(users.iter().any(|user| user.id() == first.id()));
        assert!(users.iter().any(|user| user.id() == second.id()));
    }
}

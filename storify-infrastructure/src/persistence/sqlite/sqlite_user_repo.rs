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

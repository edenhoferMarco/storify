use rusqlite::{Connection, params};
use storify_application::persistence_ports::UserRepository;
use storify_domain::entities::User;
use storify_domain::errors::UserError;
use storify_domain::value_objects::UserId;

pub struct SqliteUserRepo {
    connection: Connection,
}

impl UserRepository for SqliteUserRepo {
    fn get_user_by_id(&self, user_id: &UserId) -> Result<Option<User>, UserError> {
        todo!()
    }

    fn get_all_users(&self) -> Result<Vec<User>, UserError> {
        todo!()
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
}

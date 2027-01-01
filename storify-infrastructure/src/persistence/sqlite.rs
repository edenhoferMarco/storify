use crate::persistence::errors::PersistenceError;
use crate::persistence::sqlite::config::SqliteConfig;
use crate::persistence::sqlite::sqlite_user_repo::SqliteUserRepo;
use rusqlite::Connection;
use rusqlite_migration::{M, Migrations};
use storify_application::persistence_ports::{
    DirectoryRepository, FileRepository, SpaceRepository, UserRepository,
};
use storify_domain::entities::{Directory, Space, StoredFile, User};
use storify_domain::errors::{DirectoryError, FileError, SpaceError, UserError};
use storify_domain::value_objects::{SpaceId, UserId};

pub mod config;
pub mod sqlite_user_repo;

const MIGRATION_ARRAY: &[M] = &[M::up(include_str!("migrations/v0.sql"))];
const MIGRATIONS: Migrations = Migrations::from_slice(MIGRATION_ARRAY);

pub struct SqliteDatabaseConnection {
    connection: Connection,
}

impl SqliteDatabaseConnection {
    pub fn new(config: SqliteConfig) -> Result<Self, PersistenceError> {
        let mut connection = match config {
            SqliteConfig::InMemory => Connection::open_in_memory().map_err(|e| {
                PersistenceError::DatabaseConnectionError(
                    "In Memory Database".to_owned(),
                    e.to_string(),
                )
            })?,
            SqliteConfig::DatabaseUrl(url) => Connection::open(&url)
                .map_err(|e| PersistenceError::DatabaseConnectionError(url, e.to_string()))?,
            SqliteConfig::ExistingConnections(connection) => connection,
        };

        Self::init_db(&mut connection)?;

        Ok(Self { connection })
    }

    fn init_db(connection: &mut Connection) -> Result<(), PersistenceError> {
        MIGRATIONS
            .to_latest(connection)
            .map_err(|err| PersistenceError::InternalError(err.to_string()))?;

        connection
            .execute_batch("PRAGMA foreign_keys = ON;")
            .map_err(|err| PersistenceError::InternalError(err.to_string()))?;

        Ok(())
    }
}

impl UserRepository for SqliteDatabaseConnection {
    fn get_user_by_id(&self, user_id: &UserId) -> Result<Option<User>, UserError> {
        SqliteUserRepo::get_user_by_id(&self.connection, user_id)
    }

    fn get_all_users(&self) -> Result<Vec<User>, UserError> {
        SqliteUserRepo::get_all_users(&self.connection)
    }

    fn save_user(&self, user: &User) -> Result<(), UserError> {
        SqliteUserRepo::save_user(&self.connection, user)
    }
}

impl SpaceRepository for SqliteDatabaseConnection {
    fn save_space(&self, space: &Space) -> Result<(), SpaceError> {
        todo!()
    }

    fn get_space_by_id(&self, space_id: &SpaceId) -> Result<Option<Space>, SpaceError> {
        todo!()
    }

    fn get_all_spaces(&self) -> Result<Vec<Space>, SpaceError> {
        todo!()
    }
}

impl DirectoryRepository for SqliteDatabaseConnection {
    fn save_directory(&self, directory: &Directory) -> Result<(), DirectoryError> {
        todo!()
    }
}

impl FileRepository for SqliteDatabaseConnection {
    fn save_file(&self, file: &StoredFile) -> Result<(), FileError> {
        todo!()
    }
}

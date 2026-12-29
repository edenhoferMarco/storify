use crate::persistence::errors::PersistenceError;
use rusqlite::Connection;
use rusqlite_migration::{M, Migrations};

pub mod sqlite_user_repo;

const MIGRATION_ARRAY: &[M] = &[M::up(include_str!("migrations/v0.sql"))];
const MIGRATIONS: Migrations = Migrations::from_slice(MIGRATION_ARRAY);

pub fn init_db(connection: &mut Connection) -> Result<(), PersistenceError> {
    MIGRATIONS
        .to_latest(connection)
        .map_err(|err| PersistenceError::InternalError(err.to_string()))?;

    connection
        .execute_batch("PRAGMA foreign_keys = ON;")
        .map_err(|err| PersistenceError::InternalError(err.to_string()))?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::init_db;
    use rusqlite::Connection;
    use std::error::Error;

    #[test]
    fn init_db_prepares_a_working_database() -> Result<(), Box<dyn Error>> {
        let mut connection = Connection::open_in_memory()?;
        init_db(&mut connection)?;

        connection.execute(
            "INSERT INTO users (user_id, name) VALUES (?1, ?2)",
            ["user-1", "Test User"],
        )?;
        connection.execute(
            "INSERT INTO spaces (space_id, name) VALUES (?1, ?2)",
            ["space-1", "Test Space"],
        )?;
        connection.execute(
            "INSERT INTO members (space_id, user_id, permission) VALUES (?1, ?2, ?3)",
            ["space-1", "user-1", "Own"],
        )?;

        let foreign_keys_enabled: bool =
            connection.query_row("PRAGMA foreign_keys", [], |row| row.get(0))?;
        assert!(foreign_keys_enabled);

        let invalid_membership = connection.execute(
            "INSERT INTO members (space_id, user_id, permission) VALUES (?1, ?2, ?3)",
            ["space-1", "missing-user", "Read"],
        );
        assert!(invalid_membership.is_err());

        Ok(())
    }
}

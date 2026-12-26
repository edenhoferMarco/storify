use rusqlite::{Connection, params};
use std::error::Error;
use storify_application::persistence_ports::UserRepository;
use storify_domain::entities::User;
use storify_domain::value_objects::UserName;
use storify_infrastructure::persistence::sqlite::sqlite_user_repo::SqliteUserRepo;
use tempfile::NamedTempFile;

#[test]
fn save_user_persists_the_user() -> Result<(), Box<dyn Error>> {
    let database_file = NamedTempFile::new()?;
    let connection = Connection::open(database_file.path())?;
    connection.execute_batch(
        "CREATE TABLE users (
            user_id TEXT PRIMARY KEY NOT NULL,
            name TEXT NOT NULL
        );",
    )?;

    let repository = SqliteUserRepo::new(connection);
    let user = User::new(UserName::new("Testy Mc Testboy")?);
    repository.save_user(&user)?;
    drop(repository);

    let verification_connection = Connection::open(database_file.path())?;
    let persisted_user: (String, String) = verification_connection.query_row(
        "SELECT user_id, name FROM users WHERE user_id = ?1",
        params![user.id().as_uuid().to_string()],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )?;

    assert_eq!(persisted_user.0, user.id().as_uuid().to_string());
    assert_eq!(persisted_user.1, user.name().as_string());

    Ok(())
}

#[test]
fn save_user_updates_the_existing_user() -> Result<(), Box<dyn Error>> {
    let database_file = NamedTempFile::new()?;
    let connection = Connection::open(database_file.path())?;
    connection.execute_batch(
        "CREATE TABLE users (
            user_id TEXT PRIMARY KEY NOT NULL,
            name TEXT NOT NULL
        );",
    )?;

    let repository = SqliteUserRepo::new(connection);
    let mut user = User::new(UserName::new("Testy Mc Testboy")?);
    repository.save_user(&user)?;

    user.rename(UserName::new("Updated Testy")?);
    repository.save_user(&user)?;
    let user_id = user.id().as_uuid().to_string();
    drop(repository);

    let verification_connection = Connection::open(database_file.path())?;
    let row_count: i64 = verification_connection.query_row(
        "SELECT COUNT(*) FROM users WHERE user_id = ?1",
        params![user_id],
        |row| row.get(0),
    )?;
    let persisted_name: String = verification_connection.query_row(
        "SELECT name FROM users WHERE user_id = ?1",
        params![user_id],
        |row| row.get(0),
    )?;

    assert_eq!(row_count, 1);
    assert_eq!(persisted_name, "Updated Testy");

    Ok(())
}

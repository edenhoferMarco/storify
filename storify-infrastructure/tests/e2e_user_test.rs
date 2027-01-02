use std::assert_matches;
use std::error::Error;
use storify_application::application::Application;
use storify_application::persistence_ports::UserRepository;
use storify_domain::commands::CreateUser;
use storify_domain::errors::UserError;
use storify_domain::value_objects::UserName;
use storify_infrastructure::filesystem::no_op_filesystem::NoOpFilesystem;
use storify_infrastructure::persistence::sqlite::SqliteDatabaseConnection;
use storify_infrastructure::persistence::sqlite::config::SqliteConfig;
use tempfile::NamedTempFile;

#[test]
fn e2e_user_gets_persisted_in_database_on_create_command_received() -> Result<(), Box<dyn Error>> {
    let temp_sqlite_database = NamedTempFile::new()?;
    let sqlite = SqliteDatabaseConnection::new(SqliteConfig::DatabaseUrl(
        temp_sqlite_database.path().to_str().unwrap().to_owned(),
    ))?;
    let file_system = NoOpFilesystem::new();
    let app = Application::new(&sqlite, &sqlite, &sqlite, &sqlite, &file_system);
    let expected_name = "Testy Mc Testboy";
    let second_name = "Second Testboy";
    let user_name = UserName::new(expected_name)?;
    let second_user_name = UserName::new(second_name)?;

    let user_id = app.create_user(CreateUser::new(user_name))?;
    let second_user_id = app.create_user(CreateUser::new(second_user_name))?;

    let saved_user = sqlite
        .get_user_by_id(&user_id)?
        .expect("created user should be persisted");
    let all_users = sqlite.get_all_users()?;
    let should_be_second_user = all_users
        .iter()
        .find(|user| user.name().as_string().eq(second_name))
        .expect("user should exist");
    assert_eq!(saved_user.id(), user_id);
    assert_eq!(saved_user.name().as_string(), expected_name);
    assert_eq!(all_users.len(), 2);
    assert_eq!(should_be_second_user.id(), second_user_id);
    Ok(())
}

#[test]
fn e2e_create_user_with_existing_name_fails_and_is_not_stored_in_db() -> Result<(), Box<dyn Error>>
{
    let temp_sqlite_database = NamedTempFile::new()?;
    let sqlite = SqliteDatabaseConnection::new(SqliteConfig::DatabaseUrl(
        temp_sqlite_database.path().to_str().unwrap().to_owned(),
    ))?;
    let file_system = NoOpFilesystem::new();
    let app = Application::new(&sqlite, &sqlite, &sqlite, &sqlite, &file_system);
    let name = "Testy Mc Testboy";

    let first_user_id = app.create_user(CreateUser::new(UserName::new(name)?))?;
    let second_user_result = app.create_user(CreateUser::new(UserName::new(name)?));

    let users = sqlite.get_all_users()?;
    assert_matches!(
        second_user_result,
        Err(UserError::UsernameAlreadyTaken(existing_name)) if existing_name == name
    );
    assert_eq!(users.len(), 1);
    assert_eq!(users[0].id(), first_user_id);
    assert_eq!(users[0].name().as_string(), name);
    Ok(())
}

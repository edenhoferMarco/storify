use std::error::Error;
use storify_application::application::Application;
use storify_application::persistence_ports::UserRepository;
use storify_domain::commands::CreateUser;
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
    let user_name = UserName::new(expected_name)?;

    let user_id = app.create_user(CreateUser::new(user_name))?;

    let saved_user = sqlite
        .get_user_by_id(&user_id)?
        .expect("created user should be persisted");
    assert_eq!(saved_user.id(), user_id);
    assert_eq!(saved_user.name().as_string(), expected_name);
    Ok(())
}

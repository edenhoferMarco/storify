use rusqlite::Connection;

pub enum SqliteConfig {
    InMemory,
    DatabaseUrl(String),
    ExistingConnections(Connection),
}

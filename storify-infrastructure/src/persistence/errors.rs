use thiserror::Error;

#[derive(Error, Debug)]
pub enum PersistenceError {
    #[error("An internal error happened! '{0}'")]
    InternalError(String),
    #[error("Cannot connect to database at: '{0}'! {1}")]
    DatabaseConnectionError(String, String),
}

use storify_domain::entities::{Directory, Space, StoredFile, User};
use storify_domain::errors::{DirectoryError, FileError, SpaceError, UserError};
use storify_domain::value_objects::{SpaceId, UserId};

pub trait UserRepository {
    fn get_user_by_id(&self, user_id: &UserId) -> Result<Option<User>, UserError>;
    fn get_all_users(&self) -> Result<Vec<User>, UserError>;
    fn save_user(&self, user: &User) -> Result<(), UserError>;
}

pub trait SpaceRepository {
    fn save_space(&self, space: &Space) -> Result<(), SpaceError>;
    fn get_space_by_id(&self, space_id: &SpaceId) -> Result<Option<Space>, SpaceError>;
    fn get_all_spaces(&self) -> Result<Vec<Space>, SpaceError>;
}

pub trait DirectoryRepository {
    fn save_directory(&self, directory: &Directory) -> Result<(), DirectoryError>;
}

pub trait FileRepository {
    fn save_file(&self, file: &StoredFile) -> Result<(), FileError>;
}

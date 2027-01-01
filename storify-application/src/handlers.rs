use crate::persistence_ports::{
    DirectoryRepository, FileRepository, SpaceRepository, UserRepository,
};
use storify_domain::commands::{CreateDirectory, CreateSpace, CreateUser, StoreFile};
use storify_domain::entities::{Directory, Space, StoredFile, User};
use storify_domain::errors::{DirectoryError, FileError, SpaceError, UserError};
use storify_domain::value_objects::{DirectoryId, FileId, SpaceId, UserId};

pub struct UserHandler<'repo> {
    user_repo: &'repo dyn UserRepository,
}

impl<'repo> UserHandler<'repo> {
    pub fn new(user_repo: &'repo dyn UserRepository) -> Self {
        Self { user_repo }
    }

    pub fn receive(&self, command: CreateUser) -> Result<UserId, UserError> {
        println!("Received command: {:?}", command);
        let CreateUser { user_name } = command;
        let new_user = User::new(user_name);

        self.user_repo.save_user(&new_user)?;

        Ok(new_user.id())
    }
}

pub struct SpaceHandler<'repo> {
    space_repo: &'repo dyn SpaceRepository,
}

impl<'repo> SpaceHandler<'repo> {
    pub fn new(space_repo: &'repo dyn SpaceRepository) -> Self {
        Self { space_repo }
    }

    pub fn receive(&self, command: CreateSpace) -> Result<SpaceId, SpaceError> {
        println!("Received command: {:?}", command);
        let CreateSpace {
            space_name,
            user_id,
        } = command;
        let new_space = Space::new(space_name, user_id);

        self.space_repo.save_space(&new_space)?;

        Ok(new_space.id())
    }
}

pub struct DirectoryHandler<'repo> {
    directory_repo: &'repo dyn DirectoryRepository,
}

impl<'repo> DirectoryHandler<'repo> {
    pub fn new(directory_repo: &'repo dyn DirectoryRepository) -> Self {
        Self { directory_repo }
    }

    pub fn receive(&self, command: CreateDirectory) -> Result<DirectoryId, DirectoryError> {
        println!("Received command: {:?}", command);
        let CreateDirectory {
            directory_name,
            owning_space_id,
        } = command;
        let new_directory = Directory::new(owning_space_id, directory_name);

        self.directory_repo.save_directory(&new_directory)?;

        Ok(new_directory.id())
    }
}

pub struct FileHandler<'repo> {
    file_repo: &'repo dyn FileRepository,
}

impl<'repo> FileHandler<'repo> {
    pub fn new(file_repo: &'repo dyn FileRepository) -> Self {
        Self { file_repo }
    }

    pub fn receive(&self, command: StoreFile) -> Result<FileId, FileError> {
        println!("Received command: {:?}", command);
        let StoreFile {
            owning_directory_id,
            file_name,
        } = command;
        let new_file = StoredFile::new(file_name, owning_directory_id);

        self.file_repo.save_file(&new_file)?;

        Ok(new_file.id())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mockall::mock;
    use std::error::Error;
    use storify_domain::value_objects::{DirectoryName, FileName, SpaceName, UserName};

    mock! {
        NoOpRepository {}

        impl UserRepository for NoOpRepository {
            fn get_user_by_id(&self, user_id: &UserId) -> Result<Option<User>, UserError>;
            fn get_all_users(&self) -> Result<Vec<User>, UserError>;
            fn save_user(&self, user: &User) -> Result<(), UserError>;
        }

        impl SpaceRepository for NoOpRepository {
            fn save_space(&self, space: &Space) -> Result<(), SpaceError>;
            fn get_space_by_id(&self, space_id: &SpaceId) -> Result<Option<Space>, SpaceError>;
            fn get_all_spaces(&self) -> Result<Vec<Space>, SpaceError>;
        }

        impl DirectoryRepository for NoOpRepository {
            fn save_directory(&self, directory: &Directory) -> Result<(), DirectoryError>;
        }

        impl FileRepository for NoOpRepository {
            fn save_file(&self, file: &StoredFile) -> Result<(), FileError>;
        }
    }

    #[test]
    fn test_receive_create_user() -> Result<(), Box<dyn Error>> {
        let mut mock_repo = MockNoOpRepository::new();
        mock_repo.expect_save_user().once().returning(|_| Ok(()));
        let handler = UserHandler::new(&mock_repo);
        let user_name = UserName::new("Testy Mc Testboy")?;
        let create_user_command = CreateUser::new(user_name);

        handler.receive(create_user_command)?;

        Ok(())
    }

    #[test]
    fn test_receive_create_space() -> Result<(), Box<dyn Error>> {
        let mut mock_repo = MockNoOpRepository::new();
        mock_repo.expect_save_space().once().returning(|_| Ok(()));
        let handler = SpaceHandler::new(&mock_repo);
        let user_name = UserName::new("Testy Mc Testboy")?;
        let user = User::new(user_name);
        let user_id = user.id();
        let space_name = SpaceName::new("Testies awesome testspace")?;
        let create_space_command = CreateSpace::new(space_name, user_id);

        handler.receive(create_space_command)?;

        Ok(())
    }

    #[test]
    fn test_receive_create_directory() -> Result<(), Box<dyn Error>> {
        let mut mock_repo = MockNoOpRepository::new();
        mock_repo
            .expect_save_directory()
            .once()
            .returning(|_| Ok(()));
        let handler = DirectoryHandler::new(&mock_repo);
        let user_name = UserName::new("Testy Mc Testboy")?;
        let user = User::new(user_name);
        let user_id = user.id();
        let space_name = SpaceName::new("Testies awesome testspace")?;
        let space = Space::new(space_name, user_id);
        let dir_name = DirectoryName::new("Testies fancy new directory")?;
        let create_dir_command = CreateDirectory::new(space.id(), dir_name);

        handler.receive(create_dir_command)?;

        Ok(())
    }

    #[test]
    fn test_receive_store_file() -> Result<(), Box<dyn Error>> {
        let mut mock_repo = MockNoOpRepository::new();
        mock_repo.expect_save_file().once().returning(|_| Ok(()));
        let handler = FileHandler::new(&mock_repo);
        let user_name = UserName::new("Testy Mc Testboy")?;
        let user = User::new(user_name);
        let user_id = user.id();
        let space_name = SpaceName::new("Testies awesome testspace")?;
        let space = Space::new(space_name, user_id);
        let file_name = FileName::new("Testies terrific file")?;
        let store_file_command = StoreFile::new(space.root_dir().id(), file_name);

        handler.receive(store_file_command)?;

        Ok(())
    }
}

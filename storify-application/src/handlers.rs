use storify_domain::commands::{CreateDirectory, CreateSpace, CreateUser, StoreFile};
use storify_domain::entities::{Directory, Space, StoredFile, User};
use storify_domain::errors::UserError;
use storify_domain::ports::UserRepository;
use storify_domain::value_objects::{DirectoryId, FileId, SpaceId, UserId};

pub struct UserHandler {
    user_repo: Box<dyn UserRepository>,

}

impl UserHandler {
    pub fn new(user_repo: Box<dyn UserRepository>) -> Self {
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

pub struct SpaceHandler {

}

impl SpaceHandler {
    pub fn receive(command: CreateSpace) -> SpaceId {
        println!("Received command: {:?}", command);
        let CreateSpace { space_name, user_id } = command;
        let new_space = Space::new(space_name, user_id);

        new_space.id()
    }
}

pub struct DirectoryHandler {

}

impl DirectoryHandler {
    pub fn receive(command: CreateDirectory) -> DirectoryId {
        println!("Received command: {:?}", command);
        let CreateDirectory { directory_name, owning_space_id } = command;
        let new_directory = Directory::new(owning_space_id, directory_name);

        new_directory.id()
    }
}

pub struct FileHandler {

}

impl FileHandler {
    pub fn receive(command: StoreFile) -> FileId {
        println!("Received command: {:?}", command);
        let StoreFile { owning_directory_id, file_name } = command;
        let new_file = StoredFile::new(file_name, owning_directory_id);

        new_file.id()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use storify_domain::value_objects::{DirectoryName, FileName, SpaceName, UserName};
    use mockall::mock;

    mock! {
        NoOpRepository {}

        impl UserRepository for NoOpRepository {
            fn create_user(&self, command: CreateUser) -> Result<User, UserError>;
            fn get_user_by_id(&self, user_id: UserId) -> Result<Option<User>, UserError>;
            fn get_all_users(&self) -> Result<Vec<User>, UserError>;
            fn save_user(&self, user: &User) -> Result<(), UserError>;
        }
    }

    #[test]
    fn test_receive_create_user() -> Result<(), Box<dyn std::error::Error>> {
        let mut mock_repo = MockNoOpRepository::new();
        mock_repo.expect_save_user().once().returning(|_| Ok(()));
        let handler = UserHandler::new(Box::new(mock_repo));
        let user_name = UserName::new("Testy Mc Testboy")?;
        let create_user_command = CreateUser::new(user_name);

        handler.receive(create_user_command)?;

        Ok(())
    }

    #[test]
    fn test_receive_create_space() -> Result<(), Box<dyn std::error::Error>> {
        let user_name = UserName::new("Testy Mc Testboy")?;
        let user = User::new(user_name);
        let user_id = user.id();
        let space_name = SpaceName::new("Testies awesome testspace")?;
        let create_space_command = CreateSpace::new(space_name, user_id);

        SpaceHandler::receive(create_space_command);

        Ok(())
    }

    #[test]
    fn test_receive_create_directory() -> Result<(), Box<dyn std::error::Error>> {
        let user_name = UserName::new("Testy Mc Testboy")?;
        let user = User::new(user_name);
        let user_id = user.id();
        let space_name = SpaceName::new("Testies awesome testspace")?;
        let space = Space::new(space_name, user_id);
        let dir_name = DirectoryName::new("Testies fancy new directory")?;
        let create_dir_command = CreateDirectory::new(space.id(), dir_name);

        DirectoryHandler::receive(create_dir_command);

        Ok(())
    }

    #[test]
    fn test_receive_store_file() -> Result<(), Box<dyn std::error::Error>> {
        let user_name = UserName::new("Testy Mc Testboy")?;
        let user = User::new(user_name);
        let user_id = user.id();
        let space_name = SpaceName::new("Testies awesome testspace")?;
        let space = Space::new(space_name, user_id);
        let file_name = FileName::new("Testies terrific file")?;
        let store_file_command = StoreFile::new(space.directory_id(), file_name);

        FileHandler::receive(store_file_command);

        Ok(())
    }
}
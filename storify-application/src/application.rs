use crate::file_system_ports::FileSystem;
use crate::handlers::{DirectoryHandler, FileHandler, SpaceHandler, UserHandler};
use crate::persistence_ports::{
    DirectoryRepository, FileRepository, SpaceRepository, UserRepository,
};
use storify_domain::commands::CreateUser;
use storify_domain::errors::UserError;
use storify_domain::value_objects::UserId;

pub struct Application {
    file_system: Box<dyn FileSystem>,
    user_handler: UserHandler,
    space_handler: SpaceHandler,
    directory_handler: DirectoryHandler,
    file_handler: FileHandler,
}

impl Application {
    pub fn new(
        user_repo: Box<dyn UserRepository>,
        space_repo: Box<dyn SpaceRepository>,
        directory_repo: Box<dyn DirectoryRepository>,
        file_repo: Box<dyn FileRepository>,
        file_system: Box<dyn FileSystem>,
    ) -> Self {
        let user_handler = UserHandler::new(user_repo);
        let space_handler = SpaceHandler::new(space_repo);
        let directory_handler = DirectoryHandler::new(directory_repo);
        let file_handler = FileHandler::new(file_repo);
        Self {
            file_system,
            user_handler,
            space_handler,
            directory_handler,
            file_handler,
        }
    }

    pub fn create_user(&self, command: CreateUser) -> Result<UserId, UserError> {
        self.user_handler.receive(command)
    }
}

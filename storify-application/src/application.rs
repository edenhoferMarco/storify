use crate::file_system_ports::FileSystem;
use crate::handlers::{DirectoryHandler, FileHandler, SpaceHandler, UserHandler};
use crate::persistence_ports::{
    DirectoryRepository, FileRepository, SpaceRepository, UserRepository,
};
use storify_domain::commands::CreateUser;
use storify_domain::errors::UserError;
use storify_domain::value_objects::UserId;

pub struct Application<'repo, 'fs> {
    file_system: &'fs dyn FileSystem,
    user_handler: UserHandler<'repo>,
    space_handler: SpaceHandler<'repo>,
    directory_handler: DirectoryHandler<'repo>,
    file_handler: FileHandler<'repo>,
}

impl<'repo, 'fs> Application<'repo, 'fs> {
    pub fn new(
        user_repo: &'repo dyn UserRepository,
        space_repo: &'repo dyn SpaceRepository,
        directory_repo: &'repo dyn DirectoryRepository,
        file_repo: &'repo dyn FileRepository,
        file_system: &'fs dyn FileSystem,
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

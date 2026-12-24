use crate::handlers::UserHandler;
use crate::ports::FileSystem;
use storify_domain::commands::CreateUser;
use storify_domain::errors::UserError;
use storify_domain::ports::UserRepository;
use storify_domain::value_objects::UserId;

pub struct Application {
    file_system: Box<dyn FileSystem>,
    user_handler: UserHandler,
}

impl Application {
    pub fn new(user_repo: Box<dyn UserRepository>, file_system: Box<dyn FileSystem>) -> Self {
        let user_handler = UserHandler::new(user_repo);
        Self { file_system, user_handler }
    }

    pub fn create_user(&self, command: CreateUser) -> Result<UserId, UserError> {
        self.user_handler.receive(command)
    }
}
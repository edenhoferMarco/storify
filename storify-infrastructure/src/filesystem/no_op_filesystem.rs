use std::io::Bytes;
use storify_application::errors::FileSystemError;
use storify_application::file_system_ports::FileSystem;
use storify_domain::entities::{Directory, StoredFile};

pub struct NoOpFilesystem {}

impl NoOpFilesystem {
    pub fn new() -> Self {
        Self {}
    }
}

impl FileSystem for NoOpFilesystem {
    fn store_file(
        &self,
        file: &StoredFile,
        location: &Directory,
        data: Bytes<u8>,
    ) -> Result<(), FileSystemError> {
        // noop
        Ok(())
    }

    fn create_directory(
        &self,
        directory: &Directory,
        location: &Directory,
    ) -> Result<(), FileSystemError> {
        // noop
        Ok(())
    }

    fn get_file(
        &self,
        file: &StoredFile,
        location: &Directory,
    ) -> Result<Bytes<u8>, FileSystemError> {
        // noop
        todo!()
    }
}

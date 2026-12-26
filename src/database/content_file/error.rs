use snafu::prelude::*;

use crate::state::{error::AppStateError, logger::LoggerError};

#[derive(Debug, Snafu)]
#[snafu(visibility(pub))]
pub enum ContentFileError {
    #[snafu(display("Database operation error"))]
    DB { source: toasty::Error },
    #[snafu(display("Error during upload of {file_name}"))]
    UploadFile {
        file_name: String,
        source: std::io::Error,
    },
    #[snafu(display("Failed to save the operation log"))]
    Logger { source: LoggerError },
    #[snafu(display("Invalid or missing file name"))]
    InvalidFileName,
    #[snafu(display("File already exist"))]
    FileAlreadyExist { path: String },
}

impl From<ContentFileError> for AppStateError {
    fn from(e: ContentFileError) -> Self {
        Self::ContentFile { source: e }
    }
}

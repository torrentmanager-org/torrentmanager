use snafu::prelude::*;

use crate::helpers::normalized_path::NormalizeError;
use crate::state::error::AppStateError;
use crate::state::logger::LoggerError;

#[derive(Debug, Snafu)]
#[snafu(visibility(pub))]
pub enum ContentFolderError {
    #[snafu(display("There is already a content folder called `{name}` in the current folder."))]
    NameTaken { name: String },
    #[snafu(display("The folder name is invalid. It must not contain slashes."))]
    NameInvalid { source: NormalizeError },
    #[snafu(display("The folder path must appear absolute"))]
    PathInvalid,
    #[snafu(display("Folder {id} does not exist."))]
    NotFound { id: u64 },
    #[snafu(display("The content folder id is invalid: {id}"))]
    IDInvalid { id: String },
    #[snafu(display("Database error"))]
    DB { source: toasty::Error },
    #[snafu(display("Failed to save the operation log"))]
    Logger { source: LoggerError },
    #[snafu(display("Failed to create the folder on disk"))]
    IO { source: std::io::Error },
}

impl From<ContentFolderError> for AppStateError {
    fn from(e: ContentFolderError) -> Self {
        Self::ContentFolder { source: e }
    }
}

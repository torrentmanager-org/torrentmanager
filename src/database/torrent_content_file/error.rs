use snafu::prelude::*;

use crate::state::error::AppStateError;
use crate::state::logger::LoggerError;

#[derive(Debug, Snafu)]
#[snafu(visibility(pub))]
pub enum TorrentContentFileError {
    #[snafu(display("Must be a relative path"))]
    PathInvalid,
    #[snafu(display("TorrentContentFile {id} does not exist."))]
    NotFound { id: u64 },
    #[snafu(display("The TorrentContentFile id is invalid: {id}"))]
    IDInvalid { id: String },
    #[snafu(display("Database error"))]
    DB { source: toasty::Error },
    #[snafu(display("Failed to save the operation log"))]
    Logger { source: LoggerError },
}

impl From<TorrentContentFileError> for AppStateError {
    fn from(e: TorrentContentFileError) -> Self {
        Self::TorrentContentFile { source: e }
    }
}

use serde::{Deserialize, Serialize};

use crate::database::operation::Operation;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum TorrentContentFileOperation {
    Create {
        id: u64,
        selected: bool,
        source: String,
        dest: Option<String>,
        torrent: (u64, String),
    },
}

impl From<TorrentContentFileOperation> for Operation {
    fn from(o: TorrentContentFileOperation) -> Self {
        Self::TorrentContentFile(o)
    }
}

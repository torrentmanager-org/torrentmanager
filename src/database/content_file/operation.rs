use serde::{Deserialize, Serialize};

use crate::database::operation::Operation;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum ContentFileOperation {
    Import {
        id: u64,
        name: String,
        folder: (u64, String),
    },
}

impl From<ContentFileOperation> for Operation {
    fn from(o: ContentFileOperation) -> Self {
        Self::ContentFile(o)
    }
}

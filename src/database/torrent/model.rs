use hightorrent_api::hightorrent::{MagnetLink, TorrentFile, TorrentID};

use crate::database::torrent::TorrentError;
use crate::database::torrent::error::TorrentError::*;

use crate::{
    database::content_folder::ContentFolder,
    presenters::content_presenter::{ContentPresenter, ContentType},
};

/// A category to store associated files.
///
/// Each category has a name and an associated path on disk, where
/// symlinks to the content will be created.

#[derive(Debug, Clone, toasty::Model)]
pub struct Torrent {
    #[key]
    #[auto]
    pub id: u64,
    pub torrent_id: String,
    #[unique]
    pub torrent_file: Option<Vec<u8>>,
    pub magnet_link: String,
    pub name: String,
    #[index]
    pub content_folder_id: u64,
    #[belongs_to]
    pub content_folder: ContentFolder,
    pub status: TorrentStatus,
}

impl Torrent {
    pub fn torrent_id(&self) -> TorrentID {
        TorrentID::new(&self.torrent_id).expect("invalid TorrentID")
    }

    pub fn magnet_link(&self) -> MagnetLink {
        MagnetLink::new(&self.torrent_id).expect("invalid TorrentID")
    }

    pub fn parsed_torrent_file(&self) -> Option<TorrentFile> {
        self.torrent_file
            .as_deref()
            .and_then(|b| TorrentFile::from_slice(b).ok())
    }

    pub fn parsed_torrent_file_files(
        &self,
    ) -> Option<
        Result<
            Vec<hightorrent_api::hightorrent::TorrentContent>,
            hightorrent_api::hightorrent::TorrentFileError,
        >,
    > {
        self.parsed_torrent_file().map(|t| t.files())
    }

    pub fn torrent_contents(&self) -> Result<Vec<ContentPresenter>, TorrentError> {
        if let Some(parsed_torrent_file_files) = self.parsed_torrent_file_files() {
            match parsed_torrent_file_files {
                Ok(files) => Ok(files
                    .into_iter()
                    .enumerate()
                    .map(|(index, torrent_content)| {
                        let content_type = ContentType::TorrentContent;

                        ContentPresenter {
                            name: torrent_content.path.to_string_lossy().to_string(),
                            id: index.try_into().unwrap(),
                            icon: ContentPresenter::generate_icon(content_type),
                            content_type,
                            ..Default::default()
                        }
                    })
                    .collect()),
                Err(e) => Err(TorrentFileError { source: e }),
            }
        } else {
            Ok(vec![])
        }
    }
}

/// The status of a torrent during the import pipeline, from
/// first upload until files are imported.
#[derive(Clone, Debug, PartialEq, toasty::Embed)]
pub enum TorrentStatus {
    /// Magnet is resolving to a torrent
    Resolving,
    /// Torrent is Pending validation
    PendingValidation,
    /// Torrent is downloading data
    Downloading,
    /// Torrent is finished and imported.
    Imported,
}

impl TorrentStatus {
    pub fn list_group_item_class(&self) -> &'static str {
        match self {
            Self::Resolving => "list-group-item-danger",
            Self::PendingValidation => "list-group-item-success",
            Self::Downloading => "list-group-item-warning",
            Self::Imported => "",
        }
    }
}

impl std::fmt::Display for TorrentStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", self)
    }
}

use camino::Utf8PathBuf;
use hightorrent_api::Api;
use snafu::prelude::*;

use crate::{
    database::{
        torrent::{Torrent, TorrentStatus},
        torrent_content_file::TorrentContentFile,
    },
    routes::torrent::DownloadValidationValue,
    state::AppState,
};

#[derive(Debug, Snafu)]
pub enum DownloaderError {
    #[snafu(display("Failed to download the torrent in the Bittorrent backend"))]
    Backend { source: hightorrent_api::ApiError },
    #[snafu(display("The magnet `{name}` hasn't been resolved yet"))]
    NotResolved { name: String },
    #[snafu(display("The torrent `{name}` has already been validated"))]
    AlreadyValidated { name: String },
    #[snafu(display("Failed to save torrent state to DB"))]
    DB { source: toasty::Error },
}

pub struct Downloader<'a> {
    state: AppState,
    torrent: &'a mut Torrent,
    validation_values: Vec<DownloadValidationValue>,
}

impl<'a> Downloader<'a> {
    pub fn new(
        state: AppState,
        torrent: &'a mut Torrent,
        validation_values: Vec<DownloadValidationValue>,
    ) -> Self {
        Self {
            torrent,
            state,
            validation_values,
        }
    }

    /// Start the torrent download in the backend client.
    ///
    /// This method will:
    ///
    /// - Update the [`Torrent`] to [`TorrentStatus::Downloading`] and
    ///   save the requested file selection [`DownloadValidationValue`] as [`TorrentContentFile`]
    ///   in a single transaction
    /// - Send the torrent for the backend to download, if it's not already there
    ///
    /// This method errors if:
    ///
    /// - the magnet is still resolving
    /// - the torrent has already been validated
    ///
    /// TODO: the Downloader should run in the background and check that the torrent is indeed
    ///       running in the backend, and if not add it again. Otherwise, we may "lose" torrents
    ///       if the backend was not running, or if torrentmanager is stopped in the middle
    ///       of this operation.
    pub async fn download(self) -> Result<(), DownloaderError> {
        let torrent_path = self.torrent_path();
        let Self {
            mut state,
            torrent,
            validation_values,
        } = self;

        let torrent_file = match torrent.status {
            TorrentStatus::PendingValidation => torrent.parsed_torrent_file().unwrap(),
            TorrentStatus::Resolving => {
                return Err(DownloaderError::NotResolved {
                    name: torrent.name.clone(),
                });
            }
            TorrentStatus::Downloading | TorrentStatus::Imported => {
                return Err(DownloaderError::AlreadyValidated {
                    name: torrent.name.clone(),
                });
            }
        };

        let mut tx = state.database.transaction().await.context(DBSnafu)?;

        toasty::update!(torrent {
            status: TorrentStatus::Downloading
        })
        .exec(&mut tx)
        .await
        .context(DBSnafu)?;

        for content_file in validation_values {
            toasty::create!(TorrentContentFile {
                selected: content_file.selected,
                source: content_file.source,
                dest: content_file.dest.map(Into::into),
                torrent_id: torrent.id,
            })
            .exec(&mut tx)
            .await
            .context(DBSnafu)?;
        }

        tx.commit().await.context(DBSnafu)?;

        if state
            .torrent_client
            .get(&torrent_file.id().into())
            .await
            .context(BackendSnafu)?
            .is_none()
        {
            state
                .torrent_client
                .add()
                .save_path(torrent_path.as_str())
                .torrent(torrent_file)
                .send()
                .await
                .context(BackendSnafu)?;
        }

        Ok(())
    }

    /// Create Torrent path from config and infohash
    fn torrent_path(&self) -> Utf8PathBuf {
        self.state
            .config
            .torrent_download_dir
            .join(self.torrent.torrent_id().as_str())
    }
}

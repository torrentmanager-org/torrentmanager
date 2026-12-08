use std::collections::HashMap;

use hightorrent_api::hightorrent::{SingleTarget, TorrentContent, TorrentID, TorrentList};
use hightorrent_api::{Api, QBittorrentClient};
use snafu::prelude::*;
use toasty::Db;
use tokio::sync::broadcast::Sender;
use tokio::sync::mpsc::UnboundedSender;

use crate::config::AppConfig;
use crate::extractors::user::User;
use crate::resolver::ResolverAction;

mod context;
pub use context::AppStateContext;
pub mod error;
pub mod flash_message;
pub mod free_space;
pub mod logger;

use error::*;
use free_space::FreeSpace;
use logger::Logger;

/// Global application state.
///
/// Used to perform queries against the system, and torrentmanager's
/// database. Can be safely cloned between threads (inner mutability).
#[derive(Clone, Debug)]
pub struct AppState {
    // Global configuration for TorrentManager
    pub config: AppConfig,

    /// Turso database
    pub database: Db,

    /// Append-only log for operations
    pub logger: Logger,

    // TODO: multiple torrent backends
    pub torrent_client: QBittorrentClient,

    /// MagnetLink resolver.
    pub resolver: UnboundedSender<ResolverAction>,

    /// Broadcast channel for torrent progress to HTTP clients.
    ///
    /// More details in [`crate::progress_tracker::ProgressTracker`]
    pub progress_tracker: Sender<HashMap<TorrentID, u8>>,
}

impl AppState {
    pub async fn new(
        config: AppConfig,
        resolver: UnboundedSender<ResolverAction>,
        progress_tracker: Sender<HashMap<TorrentID, u8>>,
    ) -> Result<Self, AppStateError> {
        // TODO: config for torrent backend

        let torrent_client = QBittorrentClient::new_not_logged_in(
            &config.qbittorrent_config.web_url,
            &config.qbittorrent_config.username,
            &config.qbittorrent_config.password,
        )
        .context(InitAPISnafu)?;

        let turso_path = config.turso_path.clone();

        let database = toasty::Db::builder()
            .models(toasty::models!(crate::*))
            .connect(format!("turso:{}", turso_path).as_str())
            .await
            .context(TursoSnafu)?;

        // database.push_schema().await.unwrap();

        let logger = Logger::new(config.log_path.clone())
            .await
            .context(LoggerSnafu)?;

        Ok(Self {
            config,
            database,
            logger,
            torrent_client,
            resolver,
            progress_tracker,
        })
    }

    pub fn free_space(&self) -> Result<FreeSpace, AppStateError> {
        free_space::FreeSpace::from_path(&self.config.media_dir).context(FreeSpaceSnafu)
    }

    pub async fn torrent_list(&self) -> Result<TorrentList, AppStateError> {
        // TODO: errors
        self.torrent_client.list().await.context(APISnafu)
    }

    pub async fn torrent_get_files(
        &self,
        target: &SingleTarget,
    ) -> Result<Vec<TorrentContent>, AppStateError> {
        // TODO: errors
        self.torrent_client
            .get_files(target)
            .await
            .context(APISnafu)
    }

    pub async fn apply_migrations(
        &self,
        migrations: toasty::migration::MigrationSet,
    ) -> Result<(), AppStateError> {
        let report = migrations
            .apply(&self.database)
            .await
            .context(MigrationSnafu)?;
        log::info!("Applied {} migrations", report.applied());

        Ok(())
    }
}

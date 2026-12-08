use snafu::prelude::*;
use std::collections::HashMap;
use std::time::Duration;
use tokio::{sync::broadcast::Sender, time::sleep};

use hightorrent_api::{
    Api, QBittorrentClient,
    hightorrent::{Torrent, TorrentID, TorrentList},
};

use crate::state::error::{AppStateError, *};

pub struct Track {
    /// Client for qbittorrent
    client: QBittorrentClient,
    /// Response diff
    responses: HashMap<TorrentID, u8>,
    /// Sender
    tx: Sender<HashMap<TorrentID, u8>>,
}

impl Track {
    pub fn new(client: QBittorrentClient, sender: Sender<HashMap<TorrentID, u8>>) -> Self {
        Self {
            client,
            responses: HashMap::new(),
            tx: sender,
        }
    }

    /// Get all Torrent List and send HashMap with TorrentID and Progress
    pub async fn serve(&mut self) {
        loop {
            // initialize diff HashMap
            let mut responses: HashMap<TorrentID, u8> = HashMap::new();

            if let Ok(torrent_list) = self.get_list_torrents().await {
                for torrent_api in torrent_list {
                    let Torrent { id, progress, .. } = torrent_api;

                    // Update diff with different data
                    if Some(&progress) != self.responses.get(&id) {
                        responses.insert(id.clone(), progress.clone());
                        self.responses.insert(id, progress);
                    }
                }

                if !responses.is_empty() {
                    let _ = self.tx.send(responses.clone());
                    log::info!("UPDATING PROGRESS : {:#?}", responses.keys());
                }
            }

            sleep(Duration::from_secs(3)).await
        }
    }

    /// List all torrents
    async fn get_list_torrents(&self) -> Result<Vec<Torrent>, AppStateError> {
        let torrent_list: TorrentList = self.client.list().await.context(ClientSnafu)?;

        Ok(torrent_list.to_vec())
    }
}

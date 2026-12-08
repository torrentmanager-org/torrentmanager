use std::collections::HashMap;
use std::time::Duration;
use tokio::{sync::broadcast::Sender, time::sleep};

use hightorrent_api::{
    Api, QBittorrentClient,
    hightorrent::{Torrent, TorrentID},
};

pub struct ProgressTracker {
    /// Client for qbittorrent
    client: QBittorrentClient,
    /// Last Response
    responses: HashMap<TorrentID, u8>,
    /// Broadcast channel to the connected HTTP clients
    tx: Sender<HashMap<TorrentID, u8>>,
}

impl ProgressTracker {
    pub fn new(client: QBittorrentClient, sender: Sender<HashMap<TorrentID, u8>>) -> Self {
        Self {
            client,
            responses: HashMap::new(),
            tx: sender,
        }
    }

    /// Refresh torrent list from torrent backend and send the diff to clients
    pub async fn serve(&mut self) {
        loop {
            // Torrent progress diff compared to the last backend response
            let mut diff: HashMap<TorrentID, u8> = HashMap::new();

            if let Ok(torrent_list) = self.client.list().await {
                for torrent_api in torrent_list {
                    let Torrent { id, progress, .. } = torrent_api;

                    // Update diff with different data
                    if Some(&progress) != self.responses.get(&id) {
                        diff.insert(id.clone(), progress.clone());
                        self.responses.insert(id, progress);
                    }
                }

                if !diff.is_empty() {
                    // An error on send means there is currently no client, and not that the channel is closed/broken
                    // Link to the docs: https://docs.rs/tokio/latest/tokio/sync/broadcast/struct.Sender.html#method.send
                    let _ = self.tx.send(diff.clone());
                    log::info!(
                        "Broadcasting progress on torrents: {}",
                        diff.keys()
                            .map(|s| s.as_str())
                            .collect::<Vec<_>>()
                            .join(", ")
                    );
                }
            } else {
                log::error!("ProgressTracker: failed to refresh torrents from the backend");
            }

            sleep(Duration::from_secs(3)).await
        }
    }
}

use askama::Template;

use crate::database::torrent::{Torrent as DBTorrent, TorrentStatus};

#[derive(Template, Clone, Debug)]
#[template(path = "torrent/torrent-list-item.html")]
pub struct TorrentListItem {
    // Torrent id
    pub id: u64,
    // Name of torrent
    pub name: String,
    // Status of torrent
    pub status: TorrentStatus,
    // External ID of torrent
    pub torrent_id: String,
    // ID of content folder where we can find torrent
    pub content_folder_id: u64,
    // Count File inside Torrent from DB or Hightorrent according to TorrentStatus
    pub count_files: u64,
}

impl TorrentListItem {
    pub fn new(torrent: DBTorrent, count_files: u64) -> Self {
        Self {
            count_files,
            id: torrent.id,
            name: torrent.name,
            status: torrent.status,
            torrent_id: torrent.torrent_id,
            content_folder_id: torrent.content_folder_id,
        }
    }
}

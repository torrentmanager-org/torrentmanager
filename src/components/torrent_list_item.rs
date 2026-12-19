use askama::Template;

use crate::database::torrent::{Torrent, TorrentStatus};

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
    // All Files inside Torrent from DB or Hightorrent according to TorrentStatus
    // TODO: optimization don't compute and send entire file list to the client for all torrents in DB
    pub files: Vec<TorrentListFileItem>,
}

#[derive(Clone, Debug)]
pub struct TorrentListFileItem {
    // name of file. Actually, it's dest ou source.
    pub name: String,
}

impl From<Torrent> for TorrentListItem {
    fn from(torrent: Torrent) -> Self {
        let files = match torrent.status {
            // when resolving, no files yet
            TorrentStatus::Resolving => vec![],
            // when Pending, it's file from hightorrent
            TorrentStatus::PendingValidation => {
                if let Some(Ok(files)) = torrent.parsed_torrent_file_files() {
                    files
                        .into_iter()
                        .map(|x| TorrentListFileItem {
                            name: x.path.display().to_string(),
                        })
                        .collect()
                } else {
                    vec![]
                }
            }
            // In other status, it's file from DB (TorrentContentFile)
            TorrentStatus::Downloading | TorrentStatus::Imported => torrent
                .torrent_content_files
                .get()
                .to_vec()
                .into_iter()
                .map(|x| {
                    let name = match x.dest {
                        Some(dest) => dest,
                        None => x.source,
                    };

                    TorrentListFileItem {
                        name: name.to_string(),
                    }
                })
                .collect(),
        };

        Self {
            id: torrent.id,
            name: torrent.name,
            status: torrent.status,
            torrent_id: torrent.torrent_id,
            content_folder_id: torrent.content_folder_id,
            files,
        }
    }
}

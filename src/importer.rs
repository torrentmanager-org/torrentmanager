use crate::database::torrent::*;
use camino::{Utf8Path, Utf8PathBuf};
use hightorrent_api::{Api, QBittorrentClient, hightorrent::SingleTarget};
use snafu::prelude::*;
use std::os::unix::fs::symlink;
use std::{fs, io};
use tokio::time::{Duration, sleep};

use crate::{
    database::{
        operator::DatabaseOperator,
        torrent::{TorrentError, TorrentStatus},
    },
    state::error::ClientSnafu,
};

pub struct Importer {
    operator: DatabaseOperator,
}

impl Importer {
    pub fn new(operator: DatabaseOperator) -> Self {
        Self { operator }
    }

    pub async fn serve(&self) {
        loop {
            if let Err(error) = self.list_downloading_torrent().await {
                log::error!("Importer:: {:#?}", error);
            }

            sleep(Duration::from_millis(10000)).await
        }
    }

    pub async fn list_downloading_torrent(&self) -> Result<(), TorrentError> {
        let downloading_torrent = self
            .operator
            .torrent()
            .filter_by_status(TorrentStatus::Downloading)
            .await?;
        let client: QBittorrentClient = self.operator.clone().state.torrent_client;

        for torrent in downloading_torrent {
            let target = SingleTarget::new(&torrent.torrent_id).unwrap();

            // See if Qbittorrent is 100%
            if let Ok(qb_torrent) = client.get(&target).await.context(ClientSnafu) {
                match qb_torrent {
                    Some(qb_torrent) => {
                        if qb_torrent.progress == 100 {
                            self.operator
                                .torrent()
                                .update_status(torrent.clone(), TorrentStatus::Downloaded)
                                .await?;

                            let mut src = Utf8PathBuf::from(&qb_torrent.path);

                            if let Ok(entries) = src.read_dir_utf8() {
                                let entries: Vec<_> = entries
                                    .into_iter()
                                    .filter_map(|file| file.ok())
                                    .filter(|file| file.path().file_name().is_some())
                                    .collect();

                                if let Some(first) = entries.first()
                                    && entries.len() == 1
                                    && first.path().is_dir()
                                {
                                    src = src.join(first.path().file_name().unwrap())
                                }
                            }

                            let dst = &self
                                .operator
                                .torrent()
                                .extract_path(torrent)
                                .await
                                .context(ExtractPathSnafu)?;

                            let _ = self.symlink_recursive(&src, dst);
                        }
                    }
                    None => log::error!("There are a difference between DB and Qbittorrent"),
                }
            }
        }

        Ok(())
    }

    fn symlink_recursive(&self, src: &Utf8Path, dst: &Utf8Path) -> io::Result<()> {
        for entry in src.read_dir_utf8()? {
            let entry = entry?;
            let file_type = entry.file_type()?;
            let src_path = entry.path();
            let dst_path: Utf8PathBuf = dst.join(entry.file_name());

            if file_type.is_dir() {
                fs::create_dir_all(&dst_path)?;
                self.symlink_recursive(src_path, &dst_path)?;
            } else {
                let abs_src = src_path.canonicalize_utf8()?;
                symlink(abs_src, dst_path)?;
            }
        }
        Ok(())
    }
}

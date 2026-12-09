use snafu::prelude::*;

use std::collections::HashMap;
use std::ops::Deref;

use crate::database::operation::Table;
use crate::database::operator::{DatabaseOperator, TableOperator};

use super::*;

#[derive(Clone, Debug)]
pub struct TorrentContentFileOperator<'a> {
    pub db: &'a DatabaseOperator,
}

impl Deref for TorrentContentFileOperator<'_> {
    type Target = DatabaseOperator;

    fn deref(&self) -> &DatabaseOperator {
        self.db
    }
}

impl TableOperator for TorrentContentFileOperator<'_> {
    fn table(&self) -> Table {
        Table::TorrentContentFile
    }
}

impl TorrentContentFileOperator<'_> {
    fn db(&self) -> toasty::Db {
        self.state.database.clone()
    }

    pub async fn list(
        &self,
        torrent_id: u64,
    ) -> Result<Vec<TorrentContentFile>, TorrentContentFileError> {
        TorrentContentFile::filter(TorrentContentFile::fields().torrent_id().eq(torrent_id))
            .exec(&mut self.db())
            .await
            .context(DBSnafu)
    }

    /// List the content files across several torrents, identified by their DB id.
    ///
    /// This is used in a content folder `FolderView` to list all files from all the torrents
    /// contained in that content folder.
    pub async fn list_many(
        &self,
        torrent_ids: &[u64],
    ) -> Result<HashMap<u64, Vec<TorrentContentFile>>, TorrentContentFileError> {
        let mut map: HashMap<u64, Vec<TorrentContentFile>> =
            torrent_ids.iter().map(|id| (*id, vec![])).collect();

        for file in TorrentContentFile::filter(
            TorrentContentFile::fields()
                .torrent_id()
                .in_list(torrent_ids),
        )
        .exec(&mut self.db())
        .await
        .context(DBSnafu)?
        {
            map.get_mut(&file.torrent_id).unwrap().push(file);
        }

        Ok(map)
    }
}

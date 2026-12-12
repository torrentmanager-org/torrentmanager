use snafu::prelude::*;

use std::collections::HashMap;

use crate::database::content_folder::ContentFolderError;
use crate::database::torrent::{Torrent, TorrentError};
use crate::presenters::content::ContentPresenter;

use super::*;

#[derive(Snafu, Debug)]
pub enum FolderViewError {
    #[snafu(display("Failed to load the torrent {id} requested to be moved"))]
    MovingTorrent { id: u64, source: TorrentError },
    #[snafu(display("Failed to load the Content Folder with {id}"))]
    FolderNotFound { id: u64 },
    #[snafu(display("Failed to load the Content Folder lis "))]
    ContentFolderList { source: ContentFolderError },
}

/// A loaded folder, with all surrounding entities loaded as well:
///
/// - parents/ancestors, from the topmost to the closest
/// - direct children (non-recursive)
///
/// On the index page, `folder` is not populated.
#[derive(Clone, Debug)]
pub struct FolderView {
    pub ancestors: Vec<ContentFolder>,
    pub children: Vec<ContentPresenter>,
    pub folder: Option<ContentFolder>,
    pub torrents: Vec<Torrent>,
    pub torrent_content: HashMap<u64, Vec<ContentPresenter>>,
    pub moving_torrent: Option<Torrent>,
}

impl FolderView {
    /// Loads the top-most folder view, which is not a folder and may not have parents.
    pub async fn index(operator: &ContentFolderOperator<'_>) -> Result<Self, ContentFolderError> {
        let children = operator
            .list()
            .await?
            .into_iter()
            .filter_map(|x| match x.parent_id {
                Some(_) => None,
                None => Some(x.into()),
            })
            .collect();

        Ok(Self {
            ancestors: vec![],
            folder: None,
            children,
            torrents: vec![],
            torrent_content: HashMap::new(),
            moving_torrent: None,
        })
    }

    /// Loads a folder view for a requested folder, if it exists.
    ///
    /// Fails when:
    ///
    /// - the requested ID does not exist
    // TODO: optimize with custom query
    pub async fn from_id(
        operator: &ContentFolderOperator<'_>,
        id: u64,
        moving_id: Option<u64>,
    ) -> Result<Self, FolderViewError> {
        let list = operator.list().await.context(ContentFolderListSnafu)?;

        let folder = list
            .iter()
            .find(|x| x.id == id)
            .context(FolderNotFoundSnafu { id })?;

        let torrents = operator
            .torrent()
            .list_for_folder(folder.to_owned())
            .await
            .unwrap();

        let torrent_ids: Vec<u64> = torrents.iter().map(|t| t.id).collect();
        let torrent_content = operator
            .torrent_content_file()
            .list_many(&torrent_ids)
            .await
            .unwrap();

        let moving_torrent = if let Some(moving_id) = moving_id {
            Some(
                operator
                    .torrent()
                    .get(moving_id)
                    .await
                    .context(MovingTorrentSnafu { id: moving_id })?,
            )
        } else {
            None
        };

        Ok(Self {
            ancestors: folder
                .ancestors_from_list(&list)
                .into_iter()
                .cloned()
                .collect(),
            children: folder
                .children_from_list(&list)
                .into_iter()
                .cloned()
                .map(|item| item.into())
                .collect(),
            folder: Some(folder.clone()),
            torrents: torrents.into_iter().map(|item| item).collect(),
            torrent_content: torrent_content
                .into_iter()
                .map(|(key, value)| {
                    let value = value
                        .into_iter()
                        .map(|content_file| content_file.into())
                        .collect::<Vec<ContentPresenter>>();
                    (key, value)
                })
                .collect(),
            moving_torrent,
        })
    }
}

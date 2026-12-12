use std::fmt;

use crate::database::{
    content_folder::ContentFolder, torrent::TorrentStatus, torrent_content_file::TorrentContentFile,
};

#[derive(Clone, Debug)]
pub struct ContentPresenter {
    pub icon: String,
    pub name: String,
    pub id: u64,
    pub content_type: ContentType,
    pub status: Option<TorrentStatus>,
    pub selected: Option<bool>,
    pub presenter_id: String,
    pub parsed_torrent_file_files: Option<Vec<hightorrent_api::hightorrent::TorrentContent>>,
}

#[derive(Clone, Debug, Copy)]
pub enum ContentType {
    ContentFolder,
    TorrentContent,
    TorrentContentFile,
}

impl fmt::Display for ContentType {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let value = match self {
            Self::ContentFolder => "ContentFolder",
            Self::TorrentContent => "TorrentContent",
            Self::TorrentContentFile => "TorrentContentFile",
        };
        write!(f, "{}", value)
    }
}

impl Default for ContentPresenter {
    fn default() -> Self {
        Self {
            icon: "".to_string(),
            name: "".to_string(),
            id: 0,
            content_type: ContentType::ContentFolder,
            status: None,
            selected: None,
            presenter_id: "".to_string(),
            parsed_torrent_file_files: None,
        }
    }
}

impl ContentPresenter {
    pub fn generate_icon(content_type: ContentType) -> String {
        match content_type {
            ContentType::ContentFolder => "folder".to_string(),
            ContentType::TorrentContentFile => "file".to_string(),
            ContentType::TorrentContent => "file".to_string(),
        }
    }

    fn id(content_type: ContentType, id: u64) -> String {
        format!("{}-{}", content_type, id)
    }
}

impl From<ContentFolder> for ContentPresenter {
    fn from(item: ContentFolder) -> Self {
        let content_type = ContentType::ContentFolder;
        ContentPresenter {
            name: item.name.to_string(),
            id: item.id,
            icon: ContentPresenter::generate_icon(content_type),
            presenter_id: ContentPresenter::id(content_type, item.id),
            content_type,
            ..Default::default()
        }
    }
}

impl From<TorrentContentFile> for ContentPresenter {
    fn from(item: TorrentContentFile) -> Self {
        let name = match item.dest {
            Some(dest) => dest.to_string(),
            None => item.source.to_string(),
        };
        let content_type = ContentType::TorrentContentFile;

        ContentPresenter {
            name,
            id: item.id,
            icon: ContentPresenter::generate_icon(content_type),
            presenter_id: ContentPresenter::id(content_type, item.id),
            content_type,
            selected: Some(item.selected),
            ..Default::default()
        }
    }
}

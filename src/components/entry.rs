use askama::Template;

use crate::database::{
    content_folder::ContentFolder,
    torrent::{Torrent, TorrentStatus},
    torrent_content_file::TorrentContentFile,
};

/// A line in the folder. it can be an ContentFolder, TorrentContentfile (in DB) or TorrentContent (from torrent backend)
#[derive(Template, Clone, Debug)]
#[template(path = "components/entry.html")]
pub enum Entry {
    /// It's an folder who savec in the database
    ContentFolder {
        id: u64,
        name: String,
        href: String,
        /// ContentFolder haven't parent_id and it is at top level
        is_top_level_folder: bool,
    },
    /// a file of a torrent already saved in DB
    TorrentContentFile {
        id: u64,
        name: String,
        status: TorrentStatus,
        /// users want to download it
        selected: bool,
        form_id: String,
        /// sse name for download progress
        sse_key: String,
    },
    /// A file from torrent (hightorrent_api), not yet saved in the database
    /// because the file hasn't been validated for import yet (`TorrentStatus::PendingValidation`).
    TorrentContent {
        id: u64,
        name: String,
        status: TorrentStatus,
        form_id: String,
        /// file index used for selected file
        internal_id: u32,
    },
}

/// The right side of the component
pub enum Trailing {
    /// Show torrent download progress
    Progress {
        sse_key: String,
    },
    /// Show chevron
    Chevron,
    None,
}

impl Entry {
    /// Initializer for ContentFolder
    pub fn folder(folder: ContentFolder, query: &str) -> Self {
        Self::ContentFolder {
            id: folder.id,
            name: folder.name.to_string(),
            href: format!("/folders/{}{}", folder.id, query),
            is_top_level_folder: folder.parent_id.is_none(),
        }
    }

    /// Initializer for TorrentContentFile
    pub fn torrent_content_file(file: TorrentContentFile, torrent: &Torrent) -> Self {
        Self::TorrentContentFile {
            id: file.id,
            name: file.dest.unwrap_or(file.source).to_string(),
            status: torrent.status.clone(),
            selected: file.selected,
            form_id: format!("torrent-{}", torrent.id),
            sse_key: torrent.torrent_id.to_string(),
        }
    }

    /// Initializer for hightorrent_api::TorrentContent object
    pub fn torrent_content(
        id: usize,
        file: hightorrent_api::hightorrent::TorrentContent,
        torrent: &Torrent,
    ) -> Self {
        // Torrent should not up to 32bit integer
        let internal_id: u32 = id.try_into().unwrap_or(0);

        Self::TorrentContent {
            id: torrent.id,
            form_id: format!("torrent-{}", torrent.id),
            internal_id,
            status: torrent.status.clone(),
            name: file.path.display().to_string(),
        }
    }

    pub fn name(&self) -> &str {
        match self {
            Self::ContentFolder { name, .. }
            | Self::TorrentContentFile { name, .. }
            | Self::TorrentContent { name, .. } => name,
        }
    }

    pub fn icon(&self) -> &str {
        match self {
            Self::ContentFolder { .. } => "folder",
            _other => "file-o",
        }
    }

    pub fn update_href(&self) -> String {
        match self {
            Self::ContentFolder { id, .. } => format!("/folders/{}/update", id),
            _other => "".to_string(),
        }
    }

    pub fn selected(&self) -> &'static str {
        match self {
            Self::TorrentContentFile {
                selected: false, ..
            } => "list-group-item-secondary",
            Self::TorrentContentFile { status, .. } => status.list_group_item_class(),
            _other => "",
        }
    }

    pub fn trailing(&self) -> Trailing {
        match self {
            Self::TorrentContentFile {
                status: TorrentStatus::Downloading,
                sse_key,
                ..
            } => Trailing::Progress {
                sse_key: sse_key.to_string(),
            },
            Self::ContentFolder { .. } => Trailing::Chevron,
            _other => Trailing::None,
        }
    }

    /// This is the href attribute of ContentFolder (for now). It wraps the entry in an HTML link
    pub fn href(&self) -> Option<String> {
        match self {
            // todo ajouter la query_moving_torrent ici
            Self::ContentFolder { href, .. } => Some(href.to_string()),
            _other => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folder() -> Entry {
        Entry::ContentFolder {
            id: 3,
            name: "Books".into(),
            href: "/folders/3?moving_id=1".into(),
            is_top_level_folder: false,
        }
    }

    fn file(selected: bool, status: TorrentStatus) -> Entry {
        Entry::TorrentContentFile {
            id: 7,
            name: "book.epub".into(),
            status,
            selected,
            form_id: "torrent-1".into(),
            sse_key: "abc".into(),
        }
    }

    #[test]
    fn unselected_file_is_grey() {
        let entry = file(false, TorrentStatus::Downloading);
        assert_eq!(entry.selected(), "list-group-item-secondary");
    }

    #[test]
    fn shows_progress() {
        let entry = file(true, TorrentStatus::Downloading);
        assert!(matches!(entry.trailing(), Trailing::Progress { sse_key } if sse_key == "abc"));
    }

    #[test]
    fn folder_has_link_and_chevron() {
        let entry = folder();
        assert_eq!(entry.href().as_deref(), Some("/folders/3?moving_id=1"));
        assert!(matches!(entry.trailing(), Trailing::Chevron));
    }

    #[test]
    fn files_have_no_link() {
        assert!(file(true, TorrentStatus::Downloading).href().is_none());
    }
}

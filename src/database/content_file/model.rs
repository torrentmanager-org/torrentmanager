use crate::database::content_folder::ContentFolder;

#[derive(Debug, Clone, toasty::Model)]
pub struct ContentFile {
    #[key]
    #[auto]
    pub id: u64,
    pub name: String,
    #[index]
    pub content_folder_id: u64,
    #[belongs_to]
    pub content_folder: ContentFolder,
}

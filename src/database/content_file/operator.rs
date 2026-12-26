use crate::database::content_file::model::ContentFile;
use crate::database::content_file::{
    ContentFileError, ContentFileOperation, InvalidFileNameSnafu, LoggerSnafu, UploadFileSnafu,
};
use crate::database::content_folder::ContentFolder;
use crate::database::operation::Table;
use crate::database::operator::{DatabaseOperator, TableOperator};
use crate::routes::content_file::ContentFileForm;
use camino::{Utf8Path, Utf8PathBuf};
use snafu::prelude::*;

use std::ops::Deref;
use tokio::fs;

#[derive(Clone, Debug)]
pub struct ContentFileOperator<'a> {
    pub db: &'a DatabaseOperator,
}

impl Deref for ContentFileOperator<'_> {
    type Target = DatabaseOperator;

    fn deref(&self) -> &DatabaseOperator {
        self.db
    }
}

impl TableOperator for ContentFileOperator<'_> {
    fn table(&self) -> Table {
        Table::ContentFile
    }
}

impl ContentFileOperator<'_> {
    fn db(&self) -> toasty::Db {
        self.state.database.clone()
    }

    /// Import a torrent file. If there was previously an unresolved magnet
    /// with the same torrent ID, the previously-selected `ContentFolder` will be overriden.
    ///
    /// Fails if:
    ///
    /// - the torrent is already resolved
    /// - the torrent file is invalid
    pub async fn import(
        &self,
        content_folder: ContentFolder,
        form: ContentFileForm,
        path: Utf8PathBuf,
    ) -> Result<ContentFile, ContentFileError> {
        let file_name = form.file.metadata.file_name.context(InvalidFileNameSnafu)?;

        let Some(file_name) = Utf8Path::new(&file_name).file_name() else {
            return Err(ContentFileError::InvalidFileName);
        };

        let file_path = format!("{}/{}", path, file_name);

        let already_exist = fs::try_exists(&file_path)
            .await
            .context(UploadFileSnafu { file_name })?;

        if already_exist {
            return Err(ContentFileError::FileAlreadyExist { path: file_path });
        }

        fs::write(&file_path, &form.file.contents)
            .await
            .context(UploadFileSnafu { file_name })?;

        let model = toasty::create!(ContentFile {
            name: file_name,
            content_folder_id: content_folder.id,
        })
        .exec(&mut self.db())
        .await;

        let result = match model {
            Ok(model) => model,
            Err(e) => {
                if let Err(_) = fs::remove_file(&file_path).await {
                    log::error!("Remove file failed : {file_path}");
                }

                return Err(ContentFileError::DB { source: e });
            }
        };

        let log_result = result.clone();
        self.log_create(ContentFileOperation::Import {
            id: log_result.id,
            name: log_result.name,
            folder: (content_folder.id, content_folder.name.to_string()),
        })
        .await
        .context(LoggerSnafu)?;

        Ok(result)
    }
}

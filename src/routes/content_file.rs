use crate::state::{
    AppStateContext,
    error::{AppStateError, ContentFileSnafu, ContentFolderSnafu},
    flash_message::StatusCookie,
};
use axum::{
    body::Bytes,
    extract::Path,
    response::{IntoResponse, Response},
};
use axum_extra::extract::CookieJar;
use axum_typed_multipart::{FieldData, TryFromMultipart, TypedMultipart};
use snafu::prelude::*;

#[derive(Debug, TryFromMultipart)]
pub struct ContentFileForm {
    pub file: FieldData<Bytes>,
}

pub async fn upload_file(
    context: AppStateContext,
    Path(content_folder_id): Path<u64>,
    jar: CookieJar,
    TypedMultipart(form): TypedMultipart<ContentFileForm>,
) -> Result<Response, AppStateError> {
    let list = context
        .db
        .content_folder()
        .list()
        .await
        .context(ContentFolderSnafu)?;

    let content_folder = context
        .db
        .content_folder()
        .find_by_id(content_folder_id)
        .await
        .context(ContentFolderSnafu)?;

    let path = content_folder.path_from_list(&context.state.config.media_dir, &list);

    let content_file = context
        .db
        .content_file()
        .import(content_folder, form, path)
        .await
        .context(ContentFileSnafu)?;

    let status = StatusCookie::success(jar, "The file has been uploaded".to_string());

    // Should not fail
    let redirection_path = format!("/folders/{}", content_file.content_folder_id);

    Ok(status.redirect(&redirection_path).into_response())
}

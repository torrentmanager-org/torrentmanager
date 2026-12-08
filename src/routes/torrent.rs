use std::convert::Infallible;
use std::time::Duration;

use askama::Template;
use askama_web::WebTemplate;
use async_stream::try_stream;
use axum::extract::{Form, Path};
use axum::response::sse::Event;
use axum::response::{IntoResponse, Response, Sse};
use axum_extra::extract::CookieJar;
use axum_extra::{TypedHeader, headers};
use axum_typed_multipart::{TryFromMultipart, TypedMultipart};
use futures_util::stream::Stream;
use hightorrent_api::Api;
use hightorrent_api::hightorrent::TorrentList;
use serde::Deserialize;
use snafu::prelude::*;

use crate::database::content_folder::FolderView;
use crate::database::torrent::Torrent;
use crate::downloader::Downloader;
use crate::routes::content_folder::ContentFolderShowTemplate;
use crate::state::flash_message::{FallibleTemplate, FlashRedirect, OperationStatus, StatusCookie};
use crate::state::{AppStateContext, error::*};

/// POST multipart form submitted to /folders/ID/upload_torrent.
///
/// At this point, we don't want to do all the sanity checks,
/// simply ensure the data is well-formed to further process
/// the request.
#[derive(Clone, Debug, TryFromMultipart)]
pub struct TorrentForm {
    // axum_typed_multipart doesn't work with Vec<u8> with non-UTF8
    // content, see https://github.com/murar8/axum_typed_multipart/issues/88
    pub file: axum::body::Bytes,
}

/// POST form submitted to /folders/ID/upload_magnet
#[derive(Clone, Debug, Deserialize)]
pub struct MagnetForm {
    pub magnet: String,
}

pub async fn upload_torrent(
    context: AppStateContext,
    Path(id): Path<u64>,
    jar: CookieJar,
    TypedMultipart(form): TypedMultipart<TorrentForm>,
) -> Result<Response, AppStateError> {
    let view = FolderView::from_id(&context.db.content_folder(), id, None)
        .await
        .context(ContentFolderViewSnafu)?;

    if let Err(e) = context
        .db
        .torrent()
        .import_torrent(view.folder.clone().unwrap(), form.file)
        .await
        .context(TorrentSnafu)
    {
        let mut template = ContentFolderShowTemplate::new(context, view);
        template.with_optional_flash(Some(OperationStatus::error(e)));
        return Ok(template.into_response());
    }

    let status = StatusCookie::success(
        jar,
        "The torrent has been uploaded and is now awaiting confirmation".to_string(),
    );
    Ok(status.redirect("/torrent").into_response())
}

pub async fn upload_magnet(
    context: AppStateContext,
    Path(id): Path<u64>,
    jar: CookieJar,
    Form(form): Form<MagnetForm>,
) -> Result<Response, AppStateError> {
    let view = FolderView::from_id(&context.db.content_folder(), id, None)
        .await
        .context(ContentFolderViewSnafu)?;

    if let Err(e) = context
        .db
        .torrent()
        .import_magnet(view.folder.clone().unwrap(), form.magnet)
        .await
        .context(TorrentSnafu)
    {
        let mut template = ContentFolderShowTemplate::new(context, view);
        template.with_optional_flash(Some(OperationStatus::error(e)));
        return Ok(template.into_response());
    }

    let status = StatusCookie::success(
        jar,
        "The magnet has been uploaded and is now resolving".to_string(),
    );
    Ok(status.redirect("/torrent").into_response())
}

#[derive(Template, WebTemplate)]
#[template(path = "torrent/list.html")]
pub struct TorrentListTemplate {
    /// Global application state (errors/warnings)
    pub state: AppStateContext,
    /// Torrents stored in database
    pub torrents: Vec<Torrent>,
}

pub async fn list(context: AppStateContext) -> Result<TorrentListTemplate, AppStateError> {
    let torrents = context
        .db
        .torrent()
        .list()
        .await
        .boxed()
        .context(OtherSnafu)?;

    Ok(TorrentListTemplate {
        state: context,
        torrents,
    })
}

pub async fn download(
    context: AppStateContext,
    Path(id): Path<u64>,
    jar: CookieJar,
) -> Result<Result<FlashRedirect, Response>, AppStateError> {
    let query = context.db.torrent().get(id).await.context(TorrentSnafu);

    if let Ok(mut torrent) = query {
        Downloader::new(context.state, &mut torrent, context.db)
            .download()
            .await
            .context(TorrentDownloadSnafu)?;

        let status = StatusCookie::success(
            jar,
            format!(
                "The torrent {} has begin to download (ID: {})",
                torrent.name.clone(),
                torrent.torrent_id.clone()
            ),
        );

        let uri = format!("/folders/{}", torrent.content_folder_id);

        Ok(Ok(status.redirect(&uri)))
    } else {
        let status = StatusCookie::error(jar, "The torrent has failed to download".to_string());

        let uri = "/folders".to_string();

        Ok(Ok(status.redirect(&uri)))
    }
}

pub async fn sse_track_torrent_progress(
    context: AppStateContext,
    TypedHeader(user_agent): TypedHeader<headers::UserAgent>,
) -> Result<Sse<impl Stream<Item = Result<Event, Infallible>>>, AppStateError> {
    log::info!(
        "SSE track_torrent_progress : `{}` connected",
        user_agent.as_str()
    );

    let mut rx = context.state.track_torrent_progress_sender.subscribe();

    let torrent_list: TorrentList = context
        .state
        .torrent_client
        .list()
        .await
        .context(ClientSnafu)?;

    Ok(Sse::new(try_stream! {
        // the first time, we stream all torrents progress event
        for torrent in torrent_list.to_vec() {
            let event = Event::default()
                .data(torrent.progress.to_string())
                .event(torrent.id.to_string());
            yield event;
        };

        loop {
            if let Ok(map) = rx.recv().await {
                for (torrent_id, progress) in map {
                    let event = Event::default()
                        .data(progress.to_string())
                        .event(torrent_id.to_string());
                    yield event;
                }
            }
        }
    })
    .keep_alive(
        axum::response::sse::KeepAlive::new()
            .interval(Duration::from_secs(1))
            .text("keep-alive-text"),
    ))
}

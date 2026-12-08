use axum::Router;
use axum::routing::{get, post};
use axum::serve::Listener;
use static_serve::embed_assets;

pub mod config;
pub mod database;
pub mod downloader;
pub mod extractors;
pub mod importer;
pub mod middleware;
pub mod resolver;
pub mod routes;
pub mod state;
pub mod track_torrent_progress;

use state::error::AppStateError;
use tokio::sync::broadcast;

use crate::database::operator::DatabaseOperator;

static MIGRATIONS: toasty::migration::MigrationSet = toasty::embed_migrations!();

pub fn router(state: state::AppState) -> Router {
    // Embed the assets in the binary, generating the static_router function
    embed_assets!("assets", allow_unknown_extensions = true);

    Router::new()
        // Register dynamic routes
        .route(
            "/",
            get(|| async { axum::response::Redirect::to("/folders") }),
        )
        .route("/folders", get(routes::content_folder::index))
        .route("/folders", post(routes::content_folder::create_folder))
        .route("/progress/{view_request}", get(routes::progress::progress))
        .route("/folders/{id}", get(routes::content_folder::show))
        .route(
            "/folders/{id}",
            post(routes::content_folder::create_subfolder),
        )
        .route(
            "/folders/{id}/upload_torrent",
            post(routes::torrent::upload_torrent),
        )
        .route(
            "/folders/{id}/upload_magnet",
            post(routes::torrent::upload_magnet),
        )
        .route(
            "/track-progress-sse",
            get(routes::torrent::sse_track_torrent_progress),
        )
        .route("/torrent", get(routes::torrent::list))
        .route("/torrents/{id}/download", get(routes::torrent::download))
        .route("/logs", get(routes::logs::index))
        // Register static assets routes
        .nest("/assets", static_router())
        // Insert request timing
        .layer(axum::middleware::from_fn(middleware::timing::add_timing))
        // Allow to access global AppState from routes
        .with_state(state)
}

pub async fn serve<L>(listener: L, config: config::AppConfig) -> Result<(), AppStateError>
where
    L: Listener,
    L::Addr: std::fmt::Debug,
{
    // Create a channel so the webapp can let the resolver know
    // to resolve new magnets.
    let (sender_resolver, receiver) = tokio::sync::mpsc::unbounded_channel();

    let (track_torrent_progress_tx, _track_torrent_progress_rx1) = broadcast::channel(100);

    let state =
        state::AppState::new(config, sender_resolver, track_torrent_progress_tx.clone()).await?;

    state.apply_migrations(MIGRATIONS).await?;

    let app = router(state.clone());

    let state_2 = state.clone();

    tokio::task::spawn(async move {
        // Spawn the background task to resolve magnets
        resolver::Resolver::new(state_2, receiver)
            .await
            .serve()
            .await
    });

    let state_3 = state.clone();

    tokio::task::spawn(async move {
        // Spawn the background task to resolve magnets
        importer::Importer::new(DatabaseOperator {
            state: state_3,
            user: None,
        })
        .serve()
        .await
    });

    let state_4 = state.clone();

    tokio::task::spawn(async move {
        // Spawn the background task to resolve magnets
        track_torrent_progress::Track::new(state_4.torrent_client, track_torrent_progress_tx)
            .serve()
            .await
    });

    axum::serve(listener, app.into_make_service())
        .await
        .unwrap();

    Ok(())
}

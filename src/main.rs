use clap::Parser;
use snafu::ErrorCompat;
use snafu::prelude::*;
use tokio_listener::{Listener, SystemOptions, UserOptions};

use torrentmanager::config::{AppConfig, ConfigError};
use torrentmanager::serve;
use torrentmanager::state::error::AppStateError;

mod cli;

#[derive(Debug, Snafu)]
pub enum AppError {
    #[snafu(display("Failed to initialize TorrentManager config"))]
    Config { source: ConfigError },
    #[snafu(display("Failed to initialize AppState"))]
    State { source: AppStateError },
}

async fn main_inner() -> Result<(), AppError> {
    // Initialize logging with selected log-level
    // Use the RUST_LOG env variable.
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();

    let cli_args = cli::Args::parse();

    let config = if let Some(config_path) = &cli_args.config {
        // Config file supplied from CLI
        AppConfig::load(config_path).await.context(ConfigSnafu)?
    } else {
        // Default config
        AppConfig::load_from_xdg().await.context(ConfigSnafu)?
    };

    // CLI listen option has precedence over config file
    let listener = cli_args.listen.as_ref().unwrap_or(&config.listen);

    let sys_opts = SystemOptions::default();
    let mut usr_opts = UserOptions::default();
    // Always remove previous socket before binding
    // TODO: check file lock to see if socket still in use by other process
    usr_opts.unix_listen_unlink = true;

    // Binds to the requested listener to start the server
    let listener = Listener::bind(listener, &sys_opts, &usr_opts)
        .await
        .unwrap();

    serve(listener, config).await.context(StateSnafu)?;

    Ok(())
}

#[tokio::main(flavor = "current_thread")]
async fn main() {
    if let Err(errors) = main_inner().await {
        for error in errors.iter_chain() {
            log::error!("{error}");
        }

        std::process::exit(1);
    }
}

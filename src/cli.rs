use camino::Utf8PathBuf;
use clap::Parser;

#[derive(Debug, Parser)]
/// Demo application for tokio-listener
pub struct Args {
    /// Where to load the config from
    /// (default: ~/.local/share/torrentmanager/config.toml)
    #[arg(short, long, value_name = "FILE")]
    pub config: Option<Utf8PathBuf>,

    pub listen: Option<tokio_listener::ListenerAddress>,
}

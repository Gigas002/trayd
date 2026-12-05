//! trayctl: one-shot tray commands for scripts and bars: list the items, follow the
//! tray, activate or scroll an item, or walk its menu through a dmenu-style picker.

mod cli;
mod dmenu;
mod error;
mod ipc;
mod logger;

use std::process::ExitCode;

use clap::Parser;
use cli::Cli;

#[tokio::main]
async fn main() -> ExitCode {
    logger::init();

    match Cli::parse().run().await {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            tracing::error!(%err, "trayctl failed");
            ExitCode::from(1)
        }
    }
}

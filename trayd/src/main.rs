//! trayd: the system tray daemon. Hosts the StatusNotifier items over D-Bus and serves
//! them to bars and menus on a Unix socket (docs/IPC.md); `trayd ping` checks it runs.

mod cli;
mod config;
mod daemon;
mod error;
mod ipc;
mod logger;

use std::process::ExitCode;

use clap::Parser;

use crate::cli::{Cli, Command};
use crate::config::Config;
use crate::error::TraydBinError;

#[tokio::main]
async fn main() -> ExitCode {
    let cli = Cli::parse();

    let config = match Config::load(cli.config.as_deref()) {
        // CLI > config file > defaults.
        Ok(c) => c.with_socket_override(cli.socket),
        Err(e) => {
            eprintln!("error: {e}");
            return ExitCode::from(1);
        }
    };

    logger::init(&config.log_filter);

    match run(cli.command, config).await {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            tracing::error!(%err, "trayd failed");
            ExitCode::from(1)
        }
    }
}

async fn run(command: Option<Command>, config: Config) -> Result<(), TraydBinError> {
    match command.unwrap_or(Command::Run) {
        Command::Run => daemon::run(&config).await,
        Command::Ping => ipc::ping(&config.socket_path()?).await,
    }
}

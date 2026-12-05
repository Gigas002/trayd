//! Starting tray-tui: the first snapshot of the tray, the subscription that follows it,
//! the terminal's reader, the terminal (and putting it back), and the daemon as the loop's
//! [`Tray`] port.

use std::path::{Path, PathBuf};
use std::time::Duration;

use tokio::sync::mpsc;
use trayd_app::client::IpcClient;
use trayd_app::protocol::{MenuItem, TrayEvent};

use crate::error::TuiError;
use crate::screens::tray::{TrayScreen, Update};
use crate::ui::{self, Ports, Tray, input};

#[cfg(test)]
mod tests;

/// The daemon at a socket: a connection per request, as the user acts.
pub struct SocketTray {
    /// The daemon's socket.
    pub socket_path: PathBuf,
}

impl Tray for SocketTray {
    async fn get_menu(
        &mut self,
        app_id: &str,
        submenu_id: Option<u32>,
    ) -> Result<Vec<MenuItem>, TuiError> {
        let mut client = IpcClient::connect(&self.socket_path).await?;
        Ok(client.get_menu(app_id, submenu_id).await?)
    }

    async fn activate(&mut self, app_id: &str, item_id: u32) -> Result<(), TuiError> {
        let mut client = IpcClient::connect(&self.socket_path).await?;
        Ok(client.activate(app_id, item_id).await?)
    }
}

/// Acquire the terminal, run the event loop, then restore terminal on exit.
///
/// # Errors
///
/// When the daemon can't be reached at first, or the terminal fails.
pub async fn run(socket_path: PathBuf) -> Result<(), TuiError> {
    let mut cmd = IpcClient::connect(&socket_path).await?;
    let initial_items = cmd.get_items().await?;
    drop(cmd);

    let (update_tx, update_rx) = mpsc::channel::<Update>(32);
    tokio::spawn(subscribe_task(socket_path.clone(), update_tx));

    let (input_tx, input_rx) = mpsc::channel(32);
    input::spawn_reader(input_tx);

    // Log lines written to the terminal would draw over the UI.
    crate::logger::pause();
    // Also installs a panic hook that restores the terminal.
    let mut terminal = ratatui::init();

    let mut screen = TrayScreen::new(initial_items);
    let mut tray = SocketTray { socket_path };
    let ports = Ports {
        input: input_rx,
        updates: update_rx,
        terminal: &mut terminal,
        tray: &mut tray,
    };
    let result = ui::run(&mut screen, ports).await;

    ratatui::restore();
    crate::logger::resume();
    result
}

async fn subscribe_task(socket_path: PathBuf, tx: mpsc::Sender<Update>) {
    loop {
        match run_subscribe(&socket_path, &tx).await {
            Ok(()) => break,
            Err(e) => {
                tracing::debug!(%e, "subscribe disconnected, retrying in 1s");
                if tx.send(Update::Disconnected(e.to_string())).await.is_err() {
                    break;
                }
                tokio::time::sleep(Duration::from_secs(1)).await;
                if tx.is_closed() {
                    break;
                }
            }
        }
    }
}

async fn run_subscribe(socket_path: &Path, tx: &mpsc::Sender<Update>) -> Result<(), TuiError> {
    let mut client = IpcClient::connect(socket_path).await?;
    client.subscribe().await?;
    loop {
        match client.recv_event().await? {
            TrayEvent::Update(items) => {
                if tx.send(Update::Items(items)).await.is_err() {
                    return Ok(());
                }
            }
        }
    }
}

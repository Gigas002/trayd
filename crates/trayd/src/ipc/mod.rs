//! trayd's socket: the server ([`server`]) and `trayd ping`.

pub mod server;

use std::path::Path;

use trayd_app::client::{ClientError, IpcClient};

use crate::error::TraydBinError;

/// Asks the daemon at `socket_path` whether it answers, and prints `pong` when it does.
///
/// # Errors
///
/// [`TraydBinError::DaemonUnreachable`] when nothing listens there,
/// [`TraydBinError::UnexpectedResponse`] for anything but `pong`, and the socket's errors.
pub async fn ping(socket_path: &Path) -> Result<(), TraydBinError> {
    let mut client = IpcClient::connect(socket_path)
        .await
        .map_err(|_| TraydBinError::DaemonUnreachable(socket_path.display().to_string()))?;

    match client.ping().await {
        Ok(()) => {
            println!("pong");
            Ok(())
        }
        Err(ClientError::Io(err)) => Err(err.into()),
        Err(ClientError::Json(err)) => Err(TraydBinError::Json(err.to_string())),
        Err(_) => Err(TraydBinError::UnexpectedResponse),
    }
}

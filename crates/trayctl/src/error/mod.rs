use std::io;

use thiserror::Error;
use trayd_app::client::ClientError;

/// What went wrong.
#[derive(Debug, Error)]
pub enum CtlError {
    /// trayd isn't there, or went away.
    #[error("cannot reach trayd daemon at {0}")]
    DaemonUnreachable(String),
    /// trayd refused the request or answered something else.
    #[error("IPC error: {0}")]
    Ipc(String),
    /// The socket failed.
    #[error("I/O error: {0}")]
    Io(#[from] io::Error),
    /// trayd sent a line that is no response.
    #[error("JSON error: {0}")]
    Json(String),
    /// The dmenu command is empty.
    #[error("invalid dmenu command (empty string): {0:?}")]
    InvalidDmenuCmd(String),
    /// The dmenu command can't be run.
    #[error("failed to spawn dmenu process: {0}")]
    DmenuSpawn(String),
}

impl From<ClientError> for CtlError {
    fn from(err: ClientError) -> Self {
        match err {
            ClientError::Unreachable(err) => Self::DaemonUnreachable(err.to_string()),
            ClientError::Closed => Self::DaemonUnreachable(err.to_string()),
            ClientError::Daemon { .. } | ClientError::Unexpected(_) => Self::Ipc(err.to_string()),
            ClientError::Io(err) => Self::Io(err),
            ClientError::Json(err) => Self::Json(err.to_string()),
        }
    }
}

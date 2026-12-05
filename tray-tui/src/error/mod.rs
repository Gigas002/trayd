use thiserror::Error;
use trayd_app::client::ClientError;

/// What went wrong.
#[derive(Debug, Error)]
pub enum TuiError {
    /// The terminal or the socket failed.
    #[error("I/O: {0}")]
    Io(#[from] std::io::Error),
    /// trayd sent a line that is no response.
    #[error("JSON: {0}")]
    Json(String),
    /// The config file can't be read or used.
    #[error("config: {0}")]
    Config(String),
    /// trayd isn't there, or went away.
    #[error("cannot reach trayd daemon: {0}")]
    DaemonUnreachable(String),
    /// trayd refused the request or answered something else.
    #[error("IPC error: {0}")]
    Ipc(String),
}

impl From<ClientError> for TuiError {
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

impl From<std::convert::Infallible> for TuiError {
    fn from(never: std::convert::Infallible) -> Self {
        match never {}
    }
}

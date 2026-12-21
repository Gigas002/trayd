use thiserror::Error;

#[derive(Debug, Error)]
pub enum TraydBinError {
    #[error(transparent)]
    Host(#[from] trayd_core::TraydError),

    #[error(transparent)]
    Io(#[from] std::io::Error),

    /// A line from the daemon that is not a valid response.
    #[error("json error: {0}")]
    Json(String),

    /// The socket's line codec failed.
    #[error(transparent)]
    Codec(#[from] trayd_app::codec::CodecError),

    #[error("config error: {0}")]
    Config(String),

    #[error("daemon already running")]
    AlreadyRunning,

    #[error("another tray already owns org.kde.StatusNotifierWatcher on this bus; stop it first")]
    WatcherTaken,

    #[error("daemon not reachable at {0}")]
    DaemonUnreachable(String),

    #[error("unexpected IPC response")]
    UnexpectedResponse,

    #[error("{0} exists and is not a socket; refusing to replace it")]
    SocketPathTaken(String),
}

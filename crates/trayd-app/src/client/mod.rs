//! The socket client trayd's frontends share: one connection, a request at a time, each
//! answered before the next (or, after [`IpcClient::subscribe`], events until the daemon
//! goes).

use std::io;
use std::path::Path;

use tokio::io::BufReader;
use tokio::net::UnixStream;
use tokio::net::unix::{OwnedReadHalf, OwnedWriteHalf};

use crate::codec::{self, CodecError};
use crate::protocol::{
    Cmd, ErrorCode, IpcRequest, IpcResponse, MenuItem, MinimalTrayItem, OkPayload, OkResponse,
    Orientation, TrayEvent,
};

#[cfg(test)]
mod tests;

/// Why a call failed.
#[derive(Debug, thiserror::Error)]
pub enum ClientError {
    /// Nothing listens on the socket.
    #[error("{0}")]
    Unreachable(io::Error),
    /// The daemon closed the connection.
    #[error("connection closed")]
    Closed,
    /// The daemon refused the request.
    #[error("{code}: {message}")]
    Daemon {
        /// The kind of failure.
        code: ErrorCode,
        /// The daemon's message.
        message: String,
    },
    /// The daemon answered something else than the request asks for.
    #[error("unexpected response: {0:?}")]
    Unexpected(Box<OkResponse>),
    /// The socket failed.
    #[error("{0}")]
    Io(io::Error),
    /// The daemon's line is not a valid response.
    #[error("{0}")]
    Json(serde_json::Error),
}

impl From<CodecError> for ClientError {
    fn from(err: CodecError) -> Self {
        match err {
            CodecError::Io(err) => Self::Io(err),
            CodecError::Json(err) => Self::Json(err),
            // Only requests have a size limit; the client reads none.
            CodecError::RequestTooLong => Self::Io(io::Error::other(err.to_string())),
        }
    }
}

/// A connection to the daemon.
pub struct IpcClient {
    reader: BufReader<OwnedReadHalf>,
    writer: OwnedWriteHalf,
}

impl IpcClient {
    /// Connects to the daemon at `socket_path`.
    ///
    /// # Errors
    ///
    /// [`ClientError::Unreachable`] when nothing listens there.
    pub async fn connect(socket_path: &Path) -> Result<Self, ClientError> {
        let stream = UnixStream::connect(socket_path)
            .await
            .map_err(ClientError::Unreachable)?;
        let (read_half, write_half) = stream.into_split();
        Ok(Self {
            reader: BufReader::new(read_half),
            writer: write_half,
        })
    }

    /// Asks whether the daemon answers.
    ///
    /// # Errors
    ///
    /// The daemon's refusal, a closed connection, a bad line or the socket ([`ClientError`]);
    /// [`ClientError::Unexpected`] for anything but `pong`.
    pub async fn ping(&mut self) -> Result<(), ClientError> {
        let ok = self.call(Cmd::Ping).await?;
        match ok.payload {
            OkPayload::Pong => Ok(()),
            payload => Err(unexpected(ok.v, payload)),
        }
    }

    /// The tray's items.
    ///
    /// # Errors
    ///
    /// The daemon's refusal, a closed connection, a bad line or the socket ([`ClientError`]);
    /// [`ClientError::Unexpected`] for anything but items.
    pub async fn get_items(&mut self) -> Result<Vec<MinimalTrayItem>, ClientError> {
        let ok = self.call(Cmd::GetItems).await?;
        match ok.payload {
            OkPayload::Items { items } => Ok(items),
            payload => Err(unexpected(ok.v, payload)),
        }
    }

    /// The menu of `app_id`, or its submenu at row `submenu_id`.
    ///
    /// # Errors
    ///
    /// The daemon's refusal, a closed connection, a bad line or the socket ([`ClientError`]);
    /// [`ClientError::Unexpected`] for anything but a menu.
    pub async fn get_menu(
        &mut self,
        app_id: &str,
        submenu_id: Option<u32>,
    ) -> Result<Vec<MenuItem>, ClientError> {
        let cmd = Cmd::GetMenu {
            app_id: app_id.to_owned(),
            submenu_id,
        };
        let ok = self.call(cmd).await?;
        match ok.payload {
            OkPayload::Menu { items, .. } => Ok(items),
            payload => Err(unexpected(ok.v, payload)),
        }
    }

    /// Activates the menu row `item_id` of `app_id`, or with 0 the item itself.
    ///
    /// # Errors
    ///
    /// The daemon's refusal, a closed connection, a bad line or the socket ([`ClientError`]);
    /// [`ClientError::Unexpected`] for anything but `ack`.
    pub async fn activate(&mut self, app_id: &str, item_id: u32) -> Result<(), ClientError> {
        self.call_ack(Cmd::Activate {
            app_id: app_id.to_owned(),
            item_id,
        })
        .await
    }

    /// SNI `SecondaryActivate` at `(x, y)`.
    ///
    /// # Errors
    ///
    /// The daemon's refusal, a closed connection, a bad line or the socket ([`ClientError`]);
    /// [`ClientError::Unexpected`] for anything but `ack`.
    pub async fn secondary_activate(
        &mut self,
        app_id: &str,
        x: i32,
        y: i32,
    ) -> Result<(), ClientError> {
        self.call_ack(Cmd::SecondaryActivate {
            app_id: app_id.to_owned(),
            x,
            y,
        })
        .await
    }

    /// SNI `Scroll` by `delta` steps in `orientation`.
    ///
    /// # Errors
    ///
    /// The daemon's refusal, a closed connection, a bad line or the socket ([`ClientError`]);
    /// [`ClientError::Unexpected`] for anything but `ack`.
    pub async fn scroll(
        &mut self,
        app_id: &str,
        delta: i32,
        orientation: Orientation,
    ) -> Result<(), ClientError> {
        self.call_ack(Cmd::Scroll {
            app_id: app_id.to_owned(),
            delta,
            orientation,
        })
        .await
    }

    /// SNI `ContextMenu` at `(x, y)`.
    ///
    /// # Errors
    ///
    /// The daemon's refusal, a closed connection, a bad line or the socket ([`ClientError`]);
    /// [`ClientError::Unexpected`] for anything but `ack`.
    pub async fn context_menu(&mut self, app_id: &str, x: i32, y: i32) -> Result<(), ClientError> {
        self.call_ack(Cmd::ContextMenu {
            app_id: app_id.to_owned(),
            x,
            y,
        })
        .await
    }

    /// Subscribes to the tray's changes; read them with [`IpcClient::recv_event`].
    ///
    /// # Errors
    ///
    /// [`ClientError::Io`] when the request can't be sent.
    pub async fn subscribe(&mut self) -> Result<(), ClientError> {
        self.send(Cmd::Subscribe).await
    }

    /// The next change, after [`IpcClient::subscribe`].
    ///
    /// # Errors
    ///
    /// The daemon's refusal, a closed connection, a bad line or the socket ([`ClientError`]);
    /// [`ClientError::Unexpected`] for anything but an event.
    pub async fn recv_event(&mut self) -> Result<TrayEvent, ClientError> {
        let ok = self.recv().await?;
        match ok.payload {
            OkPayload::Event { event } => Ok(event),
            payload => Err(unexpected(ok.v, payload)),
        }
    }

    /// Sends `cmd` and expects `ack`.
    ///
    /// # Errors
    ///
    /// As [`IpcClient::call`]; [`ClientError::Unexpected`] for anything but `ack`.
    async fn call_ack(&mut self, cmd: Cmd) -> Result<(), ClientError> {
        let ok = self.call(cmd).await?;
        match ok.payload {
            OkPayload::Ack => Ok(()),
            payload => Err(unexpected(ok.v, payload)),
        }
    }

    /// Sends `cmd` and reads the answer.
    ///
    /// # Errors
    ///
    /// [`ClientError::Daemon`] when the daemon refuses it, [`ClientError::Closed`] when it
    /// goes, [`ClientError::Json`] for a line that isn't a response, and
    /// [`ClientError::Io`] when the socket fails.
    async fn call(&mut self, cmd: Cmd) -> Result<OkResponse, ClientError> {
        self.send(cmd).await?;
        self.recv().await
    }

    async fn send(&mut self, cmd: Cmd) -> Result<(), ClientError> {
        Ok(codec::write_request(&mut self.writer, &IpcRequest::new(cmd)).await?)
    }

    async fn recv(&mut self) -> Result<OkResponse, ClientError> {
        match codec::read_response(&mut self.reader).await? {
            None => Err(ClientError::Closed),
            Some(IpcResponse::Ok(ok)) => Ok(ok),
            Some(IpcResponse::Err(err)) => Err(ClientError::Daemon {
                code: err.error.code,
                message: err.error.message,
            }),
        }
    }
}

fn unexpected(v: u8, payload: OkPayload) -> ClientError {
    ClientError::Unexpected(Box::new(OkResponse { v, payload }))
}

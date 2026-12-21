//! One message per line: JSON, then a newline. Requests are read with a size limit, so a
//! client that never sends a newline can't make the daemon buffer without bound.

use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt};

use crate::protocol::{IpcRequest, IpcResponse};

#[cfg(test)]
mod tests;

/// Why a message couldn't be read or written.
#[derive(Debug, thiserror::Error)]
pub enum CodecError {
    /// The socket failed.
    #[error(transparent)]
    Io(#[from] std::io::Error),
    /// The line is not a valid message.
    #[error("json error: {0}")]
    Json(#[from] serde_json::Error),
    /// The request line is longer than [`MAX_REQUEST_LEN`].
    #[error("request longer than {MAX_REQUEST_LEN} bytes")]
    RequestTooLong,
}

/// Longest request line the daemon accepts, newline included.  Requests are
/// a few hundred bytes; the limit keeps a client that never sends a newline
/// from making the daemon buffer without bound.
pub const MAX_REQUEST_LEN: usize = 64 * 1024;

/// Read one request line.
///
/// # Errors
///
/// [`CodecError::RequestTooLong`] past [`MAX_REQUEST_LEN`] bytes,
/// [`CodecError::Json`] for a line that is not a valid request, and
/// [`CodecError::Io`] on socket errors.
pub async fn read_request<R>(reader: &mut R) -> Result<Option<IpcRequest>, CodecError>
where
    R: AsyncBufReadExt + Unpin,
{
    let mut line = Vec::new();
    let limit = MAX_REQUEST_LEN as u64 + 1;
    let n = (&mut *reader)
        .take(limit)
        .read_until(b'\n', &mut line)
        .await?;
    if n == 0 {
        return Ok(None);
    }
    if n > MAX_REQUEST_LEN {
        return Err(CodecError::RequestTooLong);
    }
    let req = serde_json::from_slice(line.trim_ascii())?;
    Ok(Some(req))
}

/// Writes `resp` as a line.
///
/// # Errors
///
/// [`CodecError::Io`] on socket errors.
pub async fn write_response<W>(writer: &mut W, resp: &IpcResponse) -> Result<(), CodecError>
where
    W: AsyncWriteExt + Unpin,
{
    let mut json = serde_json::to_string(resp)?;
    json.push('\n');
    writer.write_all(json.as_bytes()).await?;
    Ok(())
}

/// Writes `req` as a line.
///
/// # Errors
///
/// [`CodecError::Io`] on socket errors.
pub async fn write_request<W>(writer: &mut W, req: &IpcRequest) -> Result<(), CodecError>
where
    W: AsyncWriteExt + Unpin,
{
    let mut json = serde_json::to_string(req)?;
    json.push('\n');
    writer.write_all(json.as_bytes()).await?;
    Ok(())
}

/// Reads one response line; `None` when the daemon closed the connection.
///
/// # Errors
///
/// [`CodecError::Json`] for a line that is not a valid response, and
/// [`CodecError::Io`] on socket errors.
pub async fn read_response<R>(reader: &mut R) -> Result<Option<IpcResponse>, CodecError>
where
    R: AsyncBufReadExt + Unpin,
{
    let mut line = String::new();
    let n = reader.read_line(&mut line).await?;
    if n == 0 {
        return Ok(None);
    }
    let resp = serde_json::from_str(line.trim())?;
    Ok(Some(resp))
}

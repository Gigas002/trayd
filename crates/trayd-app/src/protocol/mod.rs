//! The messages of trayd's socket ([docs/IPC.md](../../docs/IPC.md)): a request per line
//! from a client, a response (or, after `subscribe`, an event) per line from the daemon.

use std::fmt;

use serde::{Deserialize, Serialize};

#[cfg(test)]
mod tests;

/// The protocol version, sent in every message as `v`.
pub const V: u8 = 1;

// Skip serializing `item_is_menu` when it is `false` (the common case).
fn is_false(b: &bool) -> bool {
    !b
}

fn is_true(b: &bool) -> bool {
    *b
}

fn yes() -> bool {
    true
}

/// Consumer → daemon request.
#[derive(Debug, Serialize, Deserialize)]
pub struct IpcRequest {
    /// The protocol version.
    pub v: u8,
    /// What is asked.
    #[serde(flatten)]
    pub cmd: Cmd,
}

impl IpcRequest {
    /// `cmd` at this protocol version.
    pub fn new(cmd: Cmd) -> Self {
        Self { v: V, cmd }
    }
}

/// IPC commands (§3.2, §3.6).
#[derive(Debug, Serialize, Deserialize, PartialEq)]
#[serde(tag = "cmd", rename_all = "snake_case")]
pub enum Cmd {
    /// Is the daemon there? Answered with `pong`.
    Ping,
    /// The tray's items now and whenever they change, as events, until the client goes.
    Subscribe,
    /// The tray's items.
    GetItems,
    /// An item's menu, or one of its submenus.
    GetMenu {
        /// The item.
        app_id: String,
        /// The submenu's row; the top of the menu when absent.
        #[serde(default)]
        submenu_id: Option<u32>,
    },
    /// A menu row, or with `item_id` 0 the item itself (SNI `Activate`).
    Activate {
        /// The item.
        app_id: String,
        /// The menu row; 0 for the item.
        item_id: u32,
    },
    /// An item's icon as pixels.
    GetPixmap {
        /// The item.
        app_id: String,
        /// The size wanted, in pixels.
        size: u32,
        /// Which icon: the normal one (default) or the overlay.
        #[serde(default)]
        icon: PixmapIcon,
    },
    /// SNI `SecondaryActivate` (usually a middle click).
    SecondaryActivate {
        /// The item.
        app_id: String,
        /// Where, on screen.
        #[serde(default)]
        x: i32,
        /// Where, on screen.
        #[serde(default)]
        y: i32,
    },
    /// SNI `Scroll`: `delta` steps (sign is the direction) in `orientation`.
    Scroll {
        /// The item.
        app_id: String,
        /// Steps; the sign is the direction.
        delta: i32,
        /// Up and down, or left and right.
        #[serde(default)]
        orientation: Orientation,
    },
    /// SNI `ContextMenu`: the app shows its own menu, for items without a
    /// DBusMenu.
    ContextMenu {
        /// The item.
        app_id: String,
        /// Where, on screen.
        #[serde(default)]
        x: i32,
        /// Where, on screen.
        #[serde(default)]
        y: i32,
    },
}

/// Which icon of an item [`Cmd::GetPixmap`] asks for.
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum PixmapIcon {
    /// The normal icon, or the attention icon while the item needs attention.
    #[default]
    Normal,
    /// The overlay (badge) icon.
    Overlay,
}

/// Scroll direction of [`Cmd::Scroll`].
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Orientation {
    /// Up and down.
    #[default]
    Vertical,
    /// Left and right.
    Horizontal,
}

impl From<Orientation> for trayd_core::ScrollOrientation {
    fn from(o: Orientation) -> Self {
        match o {
            Orientation::Vertical => Self::Vertical,
            Orientation::Horizontal => Self::Horizontal,
        }
    }
}

/// Daemon → consumer response. Tries `Err` variant first on deserialization.
#[derive(Debug, Serialize, Deserialize)]
#[serde(untagged)]
pub enum IpcResponse {
    /// A failure.
    Err(ErrResponse),
    /// An answer.
    Ok(OkResponse),
}

impl IpcResponse {
    /// An answer with `payload`.
    pub fn ok(payload: OkPayload) -> Self {
        Self::Ok(OkResponse { v: V, payload })
    }

    /// A failure with `code` and `message`.
    pub fn err(code: ErrorCode, message: impl Into<String>) -> Self {
        Self::Err(ErrResponse {
            v: V,
            error: IpcError {
                code,
                message: message.into(),
            },
        })
    }
}

/// An answer.
#[derive(Debug, Serialize, Deserialize)]
pub struct OkResponse {
    /// The protocol version.
    pub v: u8,
    /// The answer.
    #[serde(flatten)]
    pub payload: OkPayload,
}

/// A failure.
#[derive(Debug, Serialize, Deserialize)]
pub struct ErrResponse {
    /// The protocol version.
    pub v: u8,
    /// What went wrong.
    pub error: IpcError,
}

/// Successful response payloads, tagged by `"type"`.
#[derive(Debug, Serialize, Deserialize, PartialEq)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum OkPayload {
    /// The answer to `ping`.
    Pong,
    /// The tray's items.
    Items {
        /// In the order they came.
        items: Vec<MinimalTrayItem>,
    },
    /// A change, to a subscriber.
    Event {
        /// What changed.
        event: TrayEvent,
    },
    /// A menu's rows.
    Menu {
        /// The item.
        app_id: String,
        /// The rows, visible ones only.
        items: Vec<MenuItem>,
    },
    /// Done.
    Ack,
    /// An icon's pixels.
    Pixmap {
        /// The item.
        app_id: String,
        /// Requested size (from the `get_pixmap` command).
        size: u32,
        /// Actual pixel width of the returned pixmap surface.
        width: u32,
        /// Actual pixel height of the returned pixmap surface.
        height: u32,
        /// Base64-encoded ARGB32 bytes (`width × height × 4`).
        data: String,
    },
}

/// What went wrong.
#[derive(Debug, Serialize, Deserialize)]
pub struct IpcError {
    /// The kind of failure.
    pub code: ErrorCode,
    /// For people.
    pub message: String,
}

/// The kind of failure.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ErrorCode {
    /// The line was not a valid request: bad JSON, unknown command, missing
    /// field, unsupported `v`, or longer than the size limit.
    InvalidRequest,
    /// No such item (or menu row).
    NotFound,
    /// The item didn't answer on D-Bus.
    BusFailed,
    /// The `app_id` is not one trayd could have given.
    InvalidAppId,
    /// Not supported by this daemon.
    NotImplemented,
}

impl ErrorCode {
    /// The code as on the wire (`NOT_FOUND`).
    pub fn as_str(self) -> &'static str {
        match self {
            Self::InvalidRequest => "INVALID_REQUEST",
            Self::NotFound => "NOT_FOUND",
            Self::BusFailed => "BUS_FAILED",
            Self::InvalidAppId => "INVALID_APP_ID",
            Self::NotImplemented => "NOT_IMPLEMENTED",
        }
    }
}

impl fmt::Display for ErrorCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Minimal per-item snapshot sent to bar consumers.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct MinimalTrayItem {
    /// The item's id: its bus name and object path.
    pub app_id: String,
    /// Its title, if any.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// `Active`, `Passive` or `NeedsAttention`.
    pub status: String,
    /// Its icon's theme name, if any.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon_handle: Option<String>,
    /// Item category per SNI spec (e.g. `"ApplicationStatus"`, `"Communications"`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub category: Option<String>,
    /// `true` when this item is a pure menu (no application window — should not activate).
    /// Omitted from JSON when `false`.
    #[serde(default, skip_serializing_if = "is_false")]
    pub item_is_menu: bool,
    /// Tooltip title text, if any.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tooltip_title: Option<String>,
    /// Tooltip description text, if any.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tooltip_description: Option<String>,
    /// Overlay icon theme name, if set (displayed on top of the normal icon).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub overlay_icon_handle: Option<String>,
    /// Icon theme directory the app ships its own icons in, if any; icon
    /// handles may only resolve there.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon_theme_path: Option<String>,
    /// `true` when `get_pixmap` has a pixmap for the icon. Omitted when
    /// `false`.
    #[serde(default, skip_serializing_if = "is_false")]
    pub has_pixmap: bool,
    /// `true` when `get_pixmap` with `"icon": "overlay"` has a pixmap.
    /// Omitted when `false`.
    #[serde(default, skip_serializing_if = "is_false")]
    pub overlay_has_pixmap: bool,
}

/// One row in a DBusMenu tree.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct MenuItem {
    /// The row's id, for `activate` and `get_menu`.
    pub item_id: u32,
    /// Display text, mnemonic markers removed; empty for separators.
    pub label: String,
    /// Whether it opens a submenu.
    pub is_submenu: bool,
    /// `false` for greyed-out rows, which must not be activated.  Omitted
    /// when `true`.
    #[serde(default = "yes", skip_serializing_if = "is_true")]
    pub enabled: bool,
    /// `true` for a separator line.  Omitted when `false`.
    #[serde(default, skip_serializing_if = "is_false")]
    pub separator: bool,
    /// On/off state of check and radio rows; absent for plain rows.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub checked: Option<bool>,
    /// Theme icon name of the row, if any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon_name: Option<String>,
    /// The row's icon as base64-encoded PNG, if the app sent one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon_png: Option<String>,
    /// Keyboard shortcut, keys joined with `+` (`"Control+S"`); several are
    /// separated by `", "`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shortcut: Option<String>,
}

/// Events pushed to `subscribe` consumers.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "kind", content = "items", rename_all = "snake_case")]
pub enum TrayEvent {
    /// The tray's items, after a change.
    Update(Vec<MinimalTrayItem>),
}

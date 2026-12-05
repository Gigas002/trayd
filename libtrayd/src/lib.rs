//! Tray host library: D-Bus StatusNotifier + DBusMenu (no IPC, no CLI).

pub mod dbus;
/// The library's error type.
pub mod error;
pub mod host;
pub mod model;

pub use error::TraydError;
pub use host::TrayHost;
pub use model::{
    HostEvent, IconData, IconPixmap, ItemId, MenuNode, PixmapData, ScrollOrientation, ToolTip,
    TrayItem, TrayStatus,
};

/// Library version (matches workspace package version at release time).
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

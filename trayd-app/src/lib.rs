//! What trayd's frontends share: the messages of its socket ([`protocol`]), one per line
//! ([`codec`]), the client trayctl, tray-tui and `trayd ping` use ([`client`]), and the
//! items as trayctl prints them ([`output`]). The daemon's server is `trayd`'s.

pub mod client;
pub mod codec;
pub mod output;
pub mod protocol;

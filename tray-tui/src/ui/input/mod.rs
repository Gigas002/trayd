//! The terminal's input: [`spawn_reader`] reads it on a thread of its own and sends each
//! key as tray-tui's own [`Key`], and anything else (a resize) as [`Input::Other`], so the
//! loop redraws.

use std::time::Duration;

use ratatui::crossterm::event::{self, Event, KeyCode as TermKeyCode, KeyEvent, KeyModifiers};
use tokio::sync::mpsc::Sender;

#[cfg(test)]
mod tests;

/// The keys tray-tui reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyCode {
    /// A character.
    Char(char),
    /// Up arrow.
    Up,
    /// Down arrow.
    Down,
    /// Enter.
    Enter,
    /// Escape.
    Esc,
    /// Any other key.
    Other,
}

/// A key, and whether Control was held.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Key {
    /// Which key.
    pub code: KeyCode,
    /// Whether Control was held.
    pub ctrl: bool,
}

/// What the terminal reports.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Input {
    /// A key.
    Key(Key),
    /// Anything else (a resize, the mouse, focus): drawn again.
    Other,
}

/// crossterm's key as tray-tui's.
pub fn to_key(key: KeyEvent) -> Key {
    let code = match key.code {
        TermKeyCode::Char(c) => KeyCode::Char(c),
        TermKeyCode::Up => KeyCode::Up,
        TermKeyCode::Down => KeyCode::Down,
        TermKeyCode::Enter => KeyCode::Enter,
        TermKeyCode::Esc => KeyCode::Esc,
        _ => KeyCode::Other,
    };
    Key {
        code,
        ctrl: key.modifiers.contains(KeyModifiers::CONTROL),
    }
}

/// crossterm's event as tray-tui's input.
pub fn to_input(event: Event) -> Input {
    match event {
        Event::Key(key) => Input::Key(to_key(key)),
        _ => Input::Other,
    }
}

/// Reads the terminal on a blocking thread until `tx` closes or the terminal fails.
pub fn spawn_reader(tx: Sender<Input>) {
    tokio::task::spawn_blocking(move || {
        loop {
            match event::poll(Duration::from_millis(100)) {
                Ok(true) => match event::read() {
                    Ok(event) => {
                        if tx.blocking_send(to_input(event)).is_err() {
                            break;
                        }
                    }
                    Err(e) => {
                        tracing::error!(%e, "crossterm read failed");
                        break;
                    }
                },
                Ok(false) => {
                    if tx.is_closed() {
                        break;
                    }
                }
                Err(e) => {
                    tracing::error!(%e, "crossterm poll failed");
                    break;
                }
            }
        }
    });
}

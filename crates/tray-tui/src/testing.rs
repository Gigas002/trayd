//! Fakes at the loop's ports and fixtures for the tests: a tray that records what it was
//! asked and answers from a script, items and menu rows, and a screen's text.

use std::collections::VecDeque;

use ratatui::Terminal;
use ratatui::backend::TestBackend;
use trayd_app::protocol::{MenuItem, MinimalTrayItem};

use crate::error::TuiError;
use crate::screens::tray::{TrayScreen, view, view_model};
use crate::ui::Tray;
use crate::ui::input::{Key, KeyCode};

/// An item with `app_id`, `Active`, nothing else.
pub fn item(app_id: &str) -> MinimalTrayItem {
    MinimalTrayItem {
        app_id: app_id.to_owned(),
        title: None,
        status: "Active".to_owned(),
        icon_handle: None,
        category: None,
        item_is_menu: false,
        tooltip_title: None,
        tooltip_description: None,
        overlay_icon_handle: None,
        icon_theme_path: None,
        has_pixmap: false,
        overlay_has_pixmap: false,
    }
}

/// A plain, enabled menu row.
pub fn row(id: u32, label: &str, is_submenu: bool) -> MenuItem {
    MenuItem {
        item_id: id,
        label: label.to_owned(),
        is_submenu,
        enabled: true,
        separator: false,
        checked: None,
        icon_name: None,
        icon_png: None,
        shortcut: None,
    }
}

/// `screen` drawn `width` × `height`, row by row.
pub fn text(screen: &TrayScreen, width: u16, height: u16) -> String {
    let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
    terminal
        .draw(|f| view::draw(f, &view_model::build(screen)))
        .unwrap();
    let buffer = terminal.backend().buffer();
    buffer
        .content()
        .chunks(buffer.area.width as usize)
        .map(|row| row.iter().map(|c| c.symbol()).collect::<String>() + "\n")
        .collect()
}

/// What a [`FakeTray`] answers next.
pub enum Reply {
    /// These menu rows.
    Menu(Vec<MenuItem>),
    /// Done.
    Done,
    /// This failure.
    Fail(String),
}

/// A tray that answers each request with the next [`Reply`] and records the requests.
#[derive(Default)]
pub struct FakeTray {
    /// The replies, in order.
    pub replies: VecDeque<Reply>,
    /// Each request: `menu <app> <submenu>` or `activate <app> <row>`.
    pub asked: Vec<String>,
}

impl FakeTray {
    /// A tray that answers with `replies`.
    pub fn new(replies: impl IntoIterator<Item = Reply>) -> Self {
        Self {
            replies: replies.into_iter().collect(),
            asked: Vec::new(),
        }
    }
}

impl Tray for FakeTray {
    async fn get_menu(
        &mut self,
        app_id: &str,
        submenu_id: Option<u32>,
    ) -> Result<Vec<MenuItem>, TuiError> {
        self.asked.push(format!("menu {app_id} {submenu_id:?}"));
        match self.replies.pop_front() {
            Some(Reply::Menu(rows)) => Ok(rows),
            Some(Reply::Fail(err)) => Err(TuiError::Ipc(err)),
            _ => Err(TuiError::Ipc("no menu scripted".into())),
        }
    }

    async fn activate(&mut self, app_id: &str, item_id: u32) -> Result<(), TuiError> {
        self.asked.push(format!("activate {app_id} {item_id}"));
        match self.replies.pop_front() {
            Some(Reply::Done) => Ok(()),
            Some(Reply::Fail(err)) => Err(TuiError::Ipc(err)),
            _ => Err(TuiError::Ipc("no activation scripted".into())),
        }
    }
}

impl Key {
    /// `code` alone.
    pub fn new(code: KeyCode) -> Self {
        Self { code, ctrl: false }
    }

    /// `code` with Control.
    pub fn ctrl(code: KeyCode) -> Self {
        Self { code, ctrl: true }
    }
}

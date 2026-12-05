//! The tray screen: the items, or an item's menu with its submenus. This module is its
//! state and what keys and the daemon's news do to it; [`view_model`] turns it into what
//! is drawn and [`view`] draws it.
//!
//! ```text
//! ┌ System Tray ──────────────────────┐   ┌ Network › VPN ─────────────────────┐
//! │> Network  [⊞]  [Active]           │   │> [x] Wi-Fi                         │
//! │    Connected to home              │   │  ────────────────────────────────  │
//! │  Volume  [Active]                 │   │  Settings ▶  Control+S             │
//! └───────────────────────────────────┘   └────────────────────────────────────┘
//!  j/k: navigate  Enter: activate/menu  m: open menu  q: quit
//! ```
//!
//! Keys that need the daemon (a menu, an activation) come back as a [`Request`]; the loop
//! sends it and hands the answer to [`TrayScreen::answered`].

use trayd_app::protocol::{MenuItem, MinimalTrayItem};

use crate::ui::input::{Key, KeyCode};

pub mod view;
pub mod view_model;

#[cfg(test)]
mod tests;

/// One level of an open menu.
pub struct MenuLevel {
    /// The submenu's row, `None` at the top.
    #[allow(
        dead_code,
        reason = "kept with the level it opened; nothing reads it yet"
    )]
    pub submenu_id: Option<u32>,
    /// Label of the submenu row that opened this level (`None` at the top).
    pub label: Option<String>,
    /// The rows.
    pub items: Vec<MenuItem>,
    /// The selected row; never a separator while there is another row.
    pub cursor: usize,
}

impl MenuLevel {
    /// A level of `items`, on its first row that is not a separator.
    pub fn new(submenu_id: Option<u32>, label: Option<String>, items: Vec<MenuItem>) -> Self {
        let cursor = items.iter().position(|i| !i.separator).unwrap_or(0);
        Self {
            submenu_id,
            label,
            items,
            cursor,
        }
    }

    /// Move to the next non-separator row in direction `step` (±1), if any.
    fn step(&mut self, step: isize) {
        let mut at = self.cursor;
        loop {
            match at.checked_add_signed(step) {
                Some(next) if next < self.items.len() => at = next,
                _ => return,
            }
            if !self.items[at].separator {
                self.cursor = at;
                return;
            }
        }
    }
}

/// What the screen shows.
pub enum View {
    /// The tray's items.
    Items,
    /// An item's menu: the levels opened, the top first.
    Menu {
        /// The item.
        app_id: String,
        /// The levels.
        stack: Vec<MenuLevel>,
    },
}

/// What the subscription task reports.
#[derive(Debug)]
pub enum Update {
    /// A fresh snapshot of the tray.
    Items(Vec<MinimalTrayItem>),
    /// The daemon went away; the task keeps retrying.
    Disconnected(String),
}

/// What Enter (or `m`) does where the cursor is.
#[derive(Debug)]
pub enum Action {
    /// Ask the daemon for this item's menu.
    OpenMenu(String),
    /// Ask for a submenu.
    OpenSubmenu {
        /// The item.
        app_id: String,
        /// The submenu's row.
        item_id: u32,
        /// Its label, for the title.
        label: String,
    },
    /// Activate the item itself.
    PrimaryActivate(String),
    /// Activate a menu row.
    Activate {
        /// The item.
        app_id: String,
        /// The row.
        item_id: u32,
    },
    /// A greyed-out row: say so instead of activating it.
    Disabled(String),
    /// Nothing there.
    Nothing,
}

/// What the loop asks the daemon for a key.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Request {
    /// The menu of `app_id`, or with `submenu` the submenu at that row (and its label).
    Menu {
        /// The item.
        app_id: String,
        /// The submenu's row and label; the top of the menu when `None`.
        submenu: Option<(u32, String)>,
    },
    /// Activate `item_id` of `app_id` (0: the item itself).
    Activate {
        /// The item.
        app_id: String,
        /// The row, or 0.
        item_id: u32,
        /// Whether it is a menu row, so the menu closes once it's done.
        row: bool,
    },
}

/// The daemon's answer to a [`Request`].
#[derive(Debug)]
pub enum Answer {
    /// A menu's rows.
    Menu(Vec<MenuItem>),
    /// Done.
    Done,
}

/// What the loop does after a key.
#[derive(Debug, PartialEq, Eq)]
pub enum Step {
    /// Leave.
    Quit,
    /// Draw and wait for the next event.
    Continue,
    /// Send this to the daemon, then give the answer to [`TrayScreen::answered`].
    Ask(Request),
}

/// The screen's state.
pub struct TrayScreen {
    /// The tray's items, as last reported.
    pub tray_items: Vec<MinimalTrayItem>,
    /// The selected item.
    pub items_cursor: usize,
    /// The items or a menu.
    pub view: View,
    /// A message for the user, until the next key.
    pub status_msg: Option<String>,
    /// Why the daemon is unreachable, while it is.
    pub disconnected: Option<String>,
}

impl TrayScreen {
    /// The screen on `items`, on the first one.
    pub fn new(items: Vec<MinimalTrayItem>) -> Self {
        Self {
            tray_items: items,
            items_cursor: 0,
            view: View::Items,
            status_msg: None,
            disconnected: None,
        }
    }

    /// What `key` does: `q` and Ctrl+C quit; `j`/`k` and the arrows move; Esc goes back
    /// up a menu; Enter and Space act on the selected row; `m` opens the selected item's
    /// menu even when its primary action is to activate it.
    pub fn key(&mut self, key: Key) -> Step {
        self.status_msg = None;

        match key.code {
            KeyCode::Char('q') => return Step::Quit,
            KeyCode::Char('c') if key.ctrl => return Step::Quit,
            KeyCode::Esc => self.go_back(),
            KeyCode::Up | KeyCode::Char('k') => self.move_up(),
            KeyCode::Down | KeyCode::Char('j') => self.move_down(),
            KeyCode::Enter | KeyCode::Char(' ') => return self.act(self.compute_action()),
            KeyCode::Char('m') => {
                if matches!(self.view, View::Items)
                    && let Some(item) = self.tray_items.get(self.items_cursor)
                {
                    return self.act(Action::OpenMenu(item.app_id.clone()));
                }
            }
            _ => {}
        }
        Step::Continue
    }

    fn act(&mut self, action: Action) -> Step {
        match action {
            Action::Nothing => Step::Continue,
            Action::Disabled(label) => {
                self.status_msg = Some(format!("\"{label}\" is disabled"));
                Step::Continue
            }
            Action::OpenMenu(app_id) => Step::Ask(Request::Menu {
                app_id,
                submenu: None,
            }),
            Action::OpenSubmenu {
                app_id,
                item_id,
                label,
            } => Step::Ask(Request::Menu {
                app_id,
                submenu: Some((item_id, label)),
            }),
            Action::PrimaryActivate(app_id) => Step::Ask(Request::Activate {
                app_id,
                item_id: 0,
                row: false,
            }),
            Action::Activate { app_id, item_id } => Step::Ask(Request::Activate {
                app_id,
                item_id,
                row: true,
            }),
        }
    }

    /// Takes the daemon's answer to `request`: a menu opens (or a submenu goes on top), an
    /// activated row closes the menu; a failure becomes the status message.
    pub fn answered(&mut self, request: Request, answer: Result<Answer, String>) {
        let answer = match answer {
            Ok(answer) => answer,
            Err(err) => {
                self.status_msg = Some(format!("Error: {err}"));
                return;
            }
        };
        match (request, answer) {
            (
                Request::Menu {
                    app_id,
                    submenu: None,
                },
                Answer::Menu(items),
            ) => {
                self.view = View::Menu {
                    app_id,
                    stack: vec![MenuLevel::new(None, None, items)],
                };
            }
            (
                Request::Menu {
                    submenu: Some((item_id, label)),
                    ..
                },
                Answer::Menu(items),
            ) => {
                if let View::Menu { stack, .. } = &mut self.view {
                    stack.push(MenuLevel::new(Some(item_id), Some(label), items));
                }
            }
            (Request::Activate { row: true, .. }, _) => self.view = View::Items,
            (Request::Activate { row: false, .. }, _) => {}
            (Request::Menu { .. }, Answer::Done) => {}
        }
    }

    /// Take in news from the daemon.  The cursor stays on the same tray item
    /// even when items come or go before it, and an open menu closes when its
    /// item leaves the tray.
    pub fn apply_update(&mut self, update: Update) {
        let items = match update {
            Update::Disconnected(reason) => {
                self.disconnected = Some(reason);
                return;
            }
            Update::Items(items) => items,
        };
        self.disconnected = None;
        let selected = self
            .tray_items
            .get(self.items_cursor)
            .map(|i| i.app_id.clone());
        self.tray_items = items;
        self.items_cursor = selected
            .and_then(|id| self.tray_items.iter().position(|i| i.app_id == id))
            .unwrap_or_else(|| {
                self.items_cursor
                    .min(self.tray_items.len().saturating_sub(1))
            });

        if let View::Menu { app_id, .. } = &self.view
            && !self.tray_items.iter().any(|i| &i.app_id == app_id)
        {
            self.status_msg = Some(format!("{app_id} left the tray"));
            self.view = View::Items;
        }
    }

    /// What Enter does where the cursor is.
    pub fn compute_action(&self) -> Action {
        match &self.view {
            View::Items => match self.tray_items.get(self.items_cursor) {
                // Menu-only items go straight to the menu; regular items activate.
                Some(item) if item.item_is_menu => Action::OpenMenu(item.app_id.clone()),
                Some(item) => Action::PrimaryActivate(item.app_id.clone()),
                None => Action::Nothing,
            },
            View::Menu { app_id, stack } => {
                let level = match stack.last() {
                    Some(l) => l,
                    None => return Action::Nothing,
                };
                let item = match level.items.get(level.cursor) {
                    Some(i) => i,
                    None => return Action::Nothing,
                };
                if item.separator {
                    Action::Nothing
                } else if !item.enabled {
                    Action::Disabled(item.label.clone())
                } else if item.is_submenu {
                    Action::OpenSubmenu {
                        app_id: app_id.clone(),
                        item_id: item.item_id,
                        label: item.label.clone(),
                    }
                } else {
                    Action::Activate {
                        app_id: app_id.clone(),
                        item_id: item.item_id,
                    }
                }
            }
        }
    }

    /// The cursor up one item or row.
    pub fn move_up(&mut self) {
        match &mut self.view {
            View::Items => {
                self.items_cursor = self.items_cursor.saturating_sub(1);
            }
            View::Menu { stack, .. } => {
                if let Some(level) = stack.last_mut() {
                    level.step(-1);
                }
            }
        }
    }

    /// The cursor down one item or row.
    pub fn move_down(&mut self) {
        match &mut self.view {
            View::Items => {
                if self.items_cursor + 1 < self.tray_items.len() {
                    self.items_cursor += 1;
                }
            }
            View::Menu { stack, .. } => {
                if let Some(level) = stack.last_mut() {
                    level.step(1);
                }
            }
        }
    }

    /// Up one menu level; from the top, back to the items.
    pub fn go_back(&mut self) {
        let should_switch = match &mut self.view {
            View::Items => return,
            View::Menu { stack, .. } => {
                stack.pop();
                stack.is_empty()
            }
        };
        if should_switch {
            self.view = View::Items;
        }
    }
}

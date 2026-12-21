//! What the tray screen shows, built from its state: plain data, no drawing.

use trayd_tui_ui::atoms;

use super::{TrayScreen, View};

#[cfg(test)]
mod tests;

/// The whole screen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrayVm {
    /// What fills the screen above the status line.
    pub body: BodyVm,
    /// The status line.
    pub status: StatusVm,
}

/// What fills the screen above the status line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BodyVm {
    /// The tray's items.
    Items(ItemListVm),
    /// An item's menu.
    Menu(MenuVm),
    /// Nothing (a menu with no level open).
    Empty,
}

/// The item list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItemListVm {
    /// One per item.
    pub rows: Vec<ItemRowVm>,
    /// The selected row, if any.
    pub selected: Option<usize>,
}

/// An item: its line, and its tooltip under it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItemRowVm {
    /// The name (title, else id), `[⊞]` for a menu-only item, and the status.
    pub text: String,
    /// The tooltip's title, else its description.
    pub tip: Option<String>,
}

/// A menu level.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MenuVm {
    /// The item's name and the submenus opened: ` Name › Sub › Inner `.
    pub title: String,
    /// The rows.
    pub rows: Vec<MenuRowVm>,
    /// The selected row, if any.
    pub selected: Option<usize>,
}

/// A menu row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MenuRowVm {
    /// A separator line.
    Separator,
    /// A row.
    Row {
        /// The check mark, the label and ` ▶` for a submenu.
        text: String,
        /// Its keyboard shortcut.
        shortcut: Option<String>,
        /// `false` for a greyed-out row.
        enabled: bool,
    },
}

/// The status line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StatusVm {
    /// Its text.
    pub text: String,
    /// What it is.
    pub tone: Tone,
}

/// What the status line says.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    /// A failure, or why a key did nothing.
    Error,
    /// The daemon is away.
    Warning,
    /// The keys.
    Hint,
}

/// The screen for `screen`.
pub fn build(screen: &TrayScreen) -> TrayVm {
    TrayVm {
        body: body(screen),
        status: status(screen),
    }
}

fn body(screen: &TrayScreen) -> BodyVm {
    match &screen.view {
        View::Items => BodyVm::Items(ItemListVm {
            rows: screen.tray_items.iter().map(item_row).collect(),
            selected: (!screen.tray_items.is_empty()).then_some(screen.items_cursor),
        }),
        View::Menu { app_id, stack } => {
            let Some(level) = stack.last() else {
                return BodyVm::Empty;
            };

            // "Title › Submenu › Inner", named like the items list names the item.
            let name = screen
                .tray_items
                .iter()
                .find(|i| &i.app_id == app_id)
                .and_then(|i| i.title.as_deref())
                .unwrap_or(app_id);
            let mut title = format!(" {name}");
            for label in stack.iter().filter_map(|l| l.label.as_deref()) {
                title.push_str(" › ");
                title.push_str(label);
            }
            title.push(' ');

            BodyVm::Menu(MenuVm {
                title,
                rows: level.items.iter().map(menu_row).collect(),
                selected: (!level.items.is_empty()).then_some(level.cursor),
            })
        }
    }
}

fn item_row(item: &trayd_app::protocol::MinimalTrayItem) -> ItemRowVm {
    let name = item.title.as_deref().unwrap_or(item.app_id.as_str());
    // [⊞] badge signals that Enter opens the menu rather than activating.
    let menu_tag = if item.item_is_menu { "  [⊞]" } else { "" };
    ItemRowVm {
        text: format!("{name}{menu_tag}  [{}]", item.status),
        tip: item
            .tooltip_title
            .clone()
            .or_else(|| item.tooltip_description.clone()),
    }
}

fn menu_row(item: &trayd_app::protocol::MenuItem) -> MenuRowVm {
    if item.separator {
        return MenuRowVm::Separator;
    }
    let suffix = if item.is_submenu { " ▶" } else { "" };
    MenuRowVm::Row {
        text: format!("{}{}{suffix}", atoms::check_mark(item.checked), item.label),
        shortcut: item.shortcut.clone(),
        enabled: item.enabled,
    }
}

fn status(screen: &TrayScreen) -> StatusVm {
    if let Some(msg) = &screen.status_msg {
        StatusVm {
            text: msg.clone(),
            tone: Tone::Error,
        }
    } else if let Some(reason) = &screen.disconnected {
        StatusVm {
            text: format!("trayd unreachable, retrying… ({reason})"),
            tone: Tone::Warning,
        }
    } else {
        let hint = match &screen.view {
            View::Items => "j/k: navigate  Enter: activate/menu  m: open menu  q: quit",
            View::Menu { .. } => "j/k: navigate  Enter: select  Esc: back  q: quit",
        };
        StatusVm {
            text: hint.to_owned(),
            tone: Tone::Hint,
        }
    }
}

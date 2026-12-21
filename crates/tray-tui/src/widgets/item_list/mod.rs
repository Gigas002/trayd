//! The tray's items, each with its tooltip on a dim line under it.

use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::text::{Line, Text};
use ratatui::widgets::ListItem;
use trayd_tui_ui::atoms;
use trayd_tui_ui::molecules::list;
use trayd_tui_ui::tokens::Role;

use crate::screens::tray::view_model::ItemListVm;

#[cfg(test)]
mod tests;

/// Draws `vm` in `area`, titled ` System Tray `, the selected item reversed.
pub fn render(f: &mut Frame, area: Rect, vm: &ItemListVm) {
    let rows = vm
        .rows
        .iter()
        .map(|row| {
            let mut lines = vec![Line::from(row.text.clone())];
            if let Some(tip) = &row.tip {
                lines.push(Line::from(atoms::aside(tip)));
            }
            ListItem::new(Text::from(lines))
        })
        .collect();
    list::render(
        f,
        area,
        " System Tray ".into(),
        rows,
        vm.selected,
        Role::Selected,
    );
}

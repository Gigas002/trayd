//! A menu level: its rows, separators across the box, greyed-out rows dim, shortcuts
//! after the label.

use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::text::{Line, Span};
use ratatui::widgets::ListItem;
use trayd_tui_ui::atoms;
use trayd_tui_ui::molecules::list;
use trayd_tui_ui::tokens::{Role, style};

use crate::screens::tray::view_model::{MenuRowVm, MenuVm};

#[cfg(test)]
mod tests;

/// Draws `vm` in `area`, the selected row highlighted.
pub fn render(f: &mut Frame, area: Rect, vm: &MenuVm) {
    // Inside the borders and the `> ` mark.
    let width = usize::from(area.width.saturating_sub(4));
    let rows = vm
        .rows
        .iter()
        .map(|row| match row {
            MenuRowVm::Separator => atoms::separator(width),
            MenuRowVm::Row {
                text,
                shortcut,
                enabled,
            } => {
                let mut spans = vec![Span::raw(text.clone())];
                if let Some(shortcut) = shortcut {
                    spans.push(atoms::shortcut(shortcut));
                }
                let row = ListItem::new(Line::from(spans));
                if *enabled {
                    row
                } else {
                    row.style(style(Role::Dim))
                }
            }
        })
        .collect();
    list::render(
        f,
        area,
        vm.title.clone(),
        rows,
        vm.selected,
        Role::Highlight,
    );
}

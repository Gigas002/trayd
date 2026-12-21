//! A bordered list with a title, its selected row marked `> ` and styled.

use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::widgets::{Block, Borders, List, ListItem, ListState};

use crate::tokens::{Role, style};

#[cfg(test)]
mod tests;

/// Draws `rows` in a bordered box titled `title`, at `area`; the row `selected` (if any)
/// is marked and drawn in `highlight`'s style, and the list scrolls to keep it in view.
pub fn render(
    f: &mut Frame,
    area: Rect,
    title: String,
    rows: Vec<ListItem<'static>>,
    selected: Option<usize>,
    highlight: Role,
) {
    let list = List::new(rows)
        .block(Block::default().title(title).borders(Borders::ALL))
        .highlight_style(style(highlight))
        .highlight_symbol("> ");
    let mut state = ListState::default().with_selected(selected);
    f.render_stateful_widget(list, area, &mut state);
}

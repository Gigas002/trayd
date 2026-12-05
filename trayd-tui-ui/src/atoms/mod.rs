//! The smallest pieces: a status line, a check mark, a shortcut, a separator.

use ratatui::text::Span;
use ratatui::widgets::{ListItem, Paragraph};

use crate::tokens::{Role, style};

#[cfg(test)]
mod tests;

/// A one-line status: `text` after a space, in `role`'s style.
pub fn status_line(text: &str, role: Role) -> Paragraph<'static> {
    Paragraph::new(format!(" {text}")).style(style(role))
}

/// A check or radio row's mark: `[x] `, `[ ] `, or nothing for a plain row.
pub fn check_mark(checked: Option<bool>) -> &'static str {
    match checked {
        Some(true) => "[x] ",
        Some(false) => "[ ] ",
        None => "",
    }
}

/// A row's keyboard shortcut, dimmed after two spaces.
pub fn shortcut(text: &str) -> Span<'static> {
    Span::styled(format!("  {text}"), style(Role::Dim))
}

/// Secondary text on a line of its own, dimmed after two spaces (a tooltip).
pub fn aside(text: &str) -> Span<'static> {
    Span::styled(format!("  {text}"), style(Role::Dim))
}

/// A separator row `width` cells wide.
pub fn separator(width: usize) -> ListItem<'static> {
    ListItem::new("─".repeat(width)).style(style(Role::Dim))
}

//! The styles by role. The terminal's own colors, so the look follows its theme.

use ratatui::style::{Color, Modifier, Style};

#[cfg(test)]
mod tests;

/// What a piece of text is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    /// Secondary text: hints, tooltips, shortcuts, separators, disabled rows.
    Dim,
    /// A failure the user should read.
    Error,
    /// A state that will pass: the daemon is away.
    Warning,
    /// The selected row of a menu.
    Highlight,
    /// The selected row of the item list.
    Selected,
}

/// The style of `role`.
pub fn style(role: Role) -> Style {
    match role {
        Role::Dim => Style::default().fg(Color::DarkGray),
        Role::Error => Style::default().fg(Color::Red),
        Role::Warning => Style::default().fg(Color::Yellow),
        Role::Highlight => Style::default()
            .fg(Color::Yellow)
            .add_modifier(Modifier::BOLD),
        Role::Selected => Style::default().add_modifier(Modifier::REVERSED),
    }
}

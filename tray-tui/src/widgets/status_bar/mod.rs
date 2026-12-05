//! The status line: a message in red, the daemon's absence in yellow, else the keys.

use ratatui::Frame;
use ratatui::layout::Rect;
use trayd_tui_ui::atoms;
use trayd_tui_ui::tokens::Role;

use crate::screens::tray::view_model::{StatusVm, Tone};

#[cfg(test)]
mod tests;

/// Draws `vm` in `area`.
pub fn render(f: &mut Frame, area: Rect, vm: &StatusVm) {
    let role = match vm.tone {
        Tone::Error => Role::Error,
        Tone::Warning => Role::Warning,
        Tone::Hint => Role::Dim,
    };
    f.render_widget(atoms::status_line(&vm.text, role), area);
}

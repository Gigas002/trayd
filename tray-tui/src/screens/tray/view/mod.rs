//! Draws the tray screen from its view model: the items or a menu, and the status line
//! at the bottom.

use ratatui::Frame;
use ratatui::layout::{Constraint, Layout};

use super::view_model::{BodyVm, TrayVm};
use crate::widgets::{item_list, menu, status_bar};

#[cfg(test)]
mod tests;

/// Draws `vm` on `f`.
pub fn draw(f: &mut Frame, vm: &TrayVm) {
    let [content, status] =
        Layout::vertical([Constraint::Min(0), Constraint::Length(1)]).areas(f.area());

    match &vm.body {
        BodyVm::Items(items) => item_list::render(f, content, items),
        BodyVm::Menu(level) => menu::render(f, content, level),
        BodyVm::Empty => {}
    }

    status_bar::render(f, status, &vm.status);
}

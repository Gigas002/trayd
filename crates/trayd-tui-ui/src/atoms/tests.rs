use ratatui::style::Color;

use super::*;

#[test]
fn a_status_line_starts_with_a_space_in_its_role() {
    let line = status_line("hello", Role::Error);
    let mut buffer = ratatui::buffer::Buffer::empty(ratatui::layout::Rect::new(0, 0, 8, 1));
    ratatui::widgets::Widget::render(line, buffer.area, &mut buffer);
    let text: String = (0..8).map(|x| buffer[(x, 0)].symbol()).collect();
    assert_eq!(text, " hello  ");
    assert_eq!(buffer[(1, 0)].fg, Color::Red);
}

#[test]
fn check_marks_show_the_state() {
    assert_eq!(check_mark(Some(true)), "[x] ");
    assert_eq!(check_mark(Some(false)), "[ ] ");
    assert_eq!(check_mark(None), "");
}

#[test]
fn shortcuts_and_asides_are_dim_after_two_spaces() {
    assert_eq!(shortcut("Control+S").content, "  Control+S");
    assert_eq!(shortcut("Control+S").style.fg, Some(Color::DarkGray));
    assert_eq!(aside("tip").content, "  tip");
}

#[test]
fn a_separator_spans_its_width() {
    let mut buffer = ratatui::buffer::Buffer::empty(ratatui::layout::Rect::new(0, 0, 5, 1));
    let list = ratatui::widgets::List::new([separator(3)]);
    ratatui::widgets::Widget::render(list, buffer.area, &mut buffer);
    let text: String = (0..5).map(|x| buffer[(x, 0)].symbol()).collect();
    assert_eq!(text, "───  ");
    assert_eq!(buffer[(0, 0)].fg, Color::DarkGray);
}

use ratatui::style::{Color, Modifier};
use ratatui::{Terminal, backend::TestBackend};

use super::*;

#[test]
fn separators_span_the_box_and_disabled_rows_are_dim() {
    let vm = MenuVm {
        title: " App ".into(),
        rows: vec![
            MenuRowVm::Row {
                text: "Open".into(),
                shortcut: Some("Control+O".into()),
                enabled: true,
            },
            MenuRowVm::Separator,
            MenuRowVm::Row {
                text: "Greyed".into(),
                shortcut: None,
                enabled: false,
            },
        ],
        selected: Some(0),
    };
    let mut terminal = Terminal::new(TestBackend::new(24, 5)).unwrap();
    terminal.draw(|f| render(f, f.area(), &vm)).unwrap();
    let buffer = terminal.backend().buffer();
    let row = |y: u16| -> String { (0..24).map(|x| buffer[(x, y)].symbol()).collect() };

    assert_eq!(row(0), "┌ App ─────────────────┐");
    assert_eq!(row(1), "│> Open  Control+O     │");
    assert!(buffer[(3, 1)].modifier.contains(Modifier::BOLD));
    assert_eq!(buffer[(3, 1)].fg, Color::Yellow);
    // 24 wide: the borders and the mark leave 20.
    assert_eq!(row(2), format!("│  {}│", "─".repeat(20)));
    assert_eq!(buffer[(5, 3)].fg, Color::DarkGray);
}

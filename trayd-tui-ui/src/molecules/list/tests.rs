use ratatui::style::Modifier;
use ratatui::{Terminal, backend::TestBackend};

use super::*;

#[test]
fn the_selected_row_is_marked_and_styled() {
    let mut terminal = Terminal::new(TestBackend::new(12, 4)).unwrap();
    terminal
        .draw(|f| {
            let rows = vec![ListItem::new("one"), ListItem::new("two")];
            render(f, f.area(), " T ".into(), rows, Some(1), Role::Selected);
        })
        .unwrap();
    let buffer = terminal.backend().buffer();
    let row = |y: u16| -> String { (0..12).map(|x| buffer[(x, y)].symbol()).collect() };

    assert_eq!(row(0), "┌ T ───────┐");
    assert_eq!(row(1), "│  one     │");
    assert_eq!(row(2), "│> two     │");
    assert!(buffer[(3, 2)].modifier.contains(Modifier::REVERSED));
    assert!(!buffer[(3, 1)].modifier.contains(Modifier::REVERSED));
}

use ratatui::style::Modifier;
use ratatui::{Terminal, backend::TestBackend};

use super::*;
use crate::screens::tray::view_model::ItemRowVm;

#[test]
fn an_item_s_tip_is_a_dim_line_under_it_and_the_selection_is_reversed() {
    let vm = ItemListVm {
        rows: vec![
            ItemRowVm {
                text: "Network  [Active]".into(),
                tip: Some("Connected".into()),
            },
            ItemRowVm {
                text: "Volume  [Active]".into(),
                tip: None,
            },
        ],
        selected: Some(1),
    };
    let mut terminal = Terminal::new(TestBackend::new(30, 5)).unwrap();
    terminal.draw(|f| render(f, f.area(), &vm)).unwrap();
    let buffer = terminal.backend().buffer();
    let row = |y: u16| -> String { (0..30).map(|x| buffer[(x, y)].symbol()).collect() };

    assert!(row(1).starts_with("│  Network  [Active]"), "{}", row(1));
    assert!(row(2).starts_with("│    Connected"), "{}", row(2));
    assert_eq!(buffer[(5, 2)].fg, ratatui::style::Color::DarkGray);
    assert!(row(3).starts_with("│> Volume  [Active]"), "{}", row(3));
    assert!(buffer[(3, 3)].modifier.contains(Modifier::REVERSED));
}

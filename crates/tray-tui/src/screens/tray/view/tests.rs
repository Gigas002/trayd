use crate::screens::tray::TrayScreen;
use crate::testing::{item, text};

#[test]
fn the_items_fill_the_screen_above_the_keys() {
    let screen = TrayScreen::new(vec![item("org.vol")]);
    let text = text(&screen, 40, 5);
    let rows: Vec<&str> = text.lines().collect();
    assert_eq!(rows[0], "┌ System Tray ─────────────────────────┐");
    assert_eq!(rows[1], "│> org.vol  [Active]                   │");
    assert!(rows[4].starts_with(" j/k: navigate"), "{text}");
}

#[test]
fn drawing_never_panics_at_any_size() {
    let screen = TrayScreen::new(vec![item("a"), item("b")]);
    for (w, h) in [(1, 1), (2, 2), (5, 3), (80, 24)] {
        text(&screen, w, h);
    }
}

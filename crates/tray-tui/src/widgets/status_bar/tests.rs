use ratatui::style::Color;
use ratatui::{Terminal, backend::TestBackend};

use super::*;

fn colour(tone: Tone) -> Color {
    let mut terminal = Terminal::new(TestBackend::new(10, 1)).unwrap();
    let vm = StatusVm {
        text: "x".into(),
        tone,
    };
    terminal.draw(|f| render(f, f.area(), &vm)).unwrap();
    terminal.backend().buffer()[(1, 0)].fg
}

#[test]
fn each_tone_has_its_colour() {
    assert_eq!(colour(Tone::Error), Color::Red);
    assert_eq!(colour(Tone::Warning), Color::Yellow);
    assert_eq!(colour(Tone::Hint), Color::DarkGray);
}

use ratatui::crossterm::event::{Event, KeyCode as TermKeyCode, KeyEvent, KeyModifiers};

use super::*;

#[test]
fn keys_keep_their_code_and_control() {
    let key = |code, modifiers| to_key(KeyEvent::new(code, modifiers));
    assert_eq!(
        key(TermKeyCode::Char('c'), KeyModifiers::CONTROL),
        Key::ctrl(KeyCode::Char('c'))
    );
    assert_eq!(
        key(TermKeyCode::Char('j'), KeyModifiers::SHIFT),
        Key::new(KeyCode::Char('j'))
    );
    assert_eq!(
        key(TermKeyCode::Up, KeyModifiers::NONE),
        Key::new(KeyCode::Up)
    );
    assert_eq!(
        key(TermKeyCode::Down, KeyModifiers::NONE),
        Key::new(KeyCode::Down)
    );
    assert_eq!(
        key(TermKeyCode::Enter, KeyModifiers::NONE),
        Key::new(KeyCode::Enter)
    );
    assert_eq!(
        key(TermKeyCode::Esc, KeyModifiers::NONE),
        Key::new(KeyCode::Esc)
    );
    assert_eq!(
        key(TermKeyCode::F(1), KeyModifiers::NONE),
        Key::new(KeyCode::Other)
    );
}

#[test]
fn anything_but_a_key_redraws() {
    assert_eq!(to_input(Event::Resize(80, 24)), Input::Other);
    assert_eq!(
        to_input(Event::Key(KeyEvent::new(
            TermKeyCode::Esc,
            KeyModifiers::NONE
        ))),
        Input::Key(Key::new(KeyCode::Esc))
    );
}

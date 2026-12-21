use ratatui::backend::TestBackend;
use tokio::sync::mpsc;

use super::input::{Input, Key, KeyCode};
use super::*;
use crate::testing::{FakeTray, Reply, item, row};

/// Runs the loop on `screen` with `inputs` and `updates` (sent before it starts), until
/// the inputs end; what the tray was asked and the last frame.
async fn run_with(
    screen: &mut TrayScreen,
    tray: &mut FakeTray,
    inputs: Vec<Input>,
    updates: Vec<Update>,
) -> String {
    let (input_tx, input_rx) = mpsc::channel(64);
    let (update_tx, update_rx) = mpsc::channel(64);
    for update in updates {
        update_tx.send(update).await.unwrap();
    }
    for input in inputs {
        input_tx.send(input).await.unwrap();
    }
    drop(input_tx);
    let mut terminal = Terminal::new(TestBackend::new(40, 8)).unwrap();
    let ports = Ports {
        input: input_rx,
        updates: update_rx,
        terminal: &mut terminal,
        tray,
    };
    run(screen, ports).await.unwrap();
    drop(update_tx);
    terminal
        .backend()
        .buffer()
        .content()
        .iter()
        .map(|c| c.symbol())
        .collect()
}

#[tokio::test]
async fn keys_go_to_the_tray_and_its_answers_to_the_screen() {
    let mut screen = TrayScreen::new(vec![item("a")]);
    let mut tray = FakeTray::new([
        Reply::Menu(vec![row(1, "Open", false)]),
        Reply::Done,
        Reply::Fail("BUS_FAILED: no answer".into()),
    ]);
    let key = |code| Input::Key(Key::new(code));

    let last = run_with(
        &mut screen,
        &mut tray,
        vec![
            key(KeyCode::Char('m')),
            key(KeyCode::Enter),
            key(KeyCode::Enter),
            Input::Other,
        ],
        vec![],
    )
    .await;

    assert_eq!(tray.asked, ["menu a None", "activate a 1", "activate a 0"]);
    assert_eq!(
        screen.status_msg.as_deref(),
        Some("Error: IPC error: BUS_FAILED: no answer")
    );
    assert!(last.contains("Error: IPC error: BUS_FAILED"), "{last}");
}

#[tokio::test]
async fn q_leaves_and_the_news_are_taken_in() {
    let mut screen = TrayScreen::new(vec![]);
    let mut tray = FakeTray::default();
    let (input_tx, input_rx) = mpsc::channel(4);
    let (update_tx, update_rx) = mpsc::channel(4);
    update_tx
        .send(Update::Items(vec![item("b")]))
        .await
        .unwrap();
    let mut terminal = Terminal::new(TestBackend::new(40, 8)).unwrap();
    let ports = Ports {
        input: input_rx,
        updates: update_rx,
        terminal: &mut terminal,
        tray: &mut tray,
    };
    let quit = async {
        // The update is queued first; the loop takes it before the key.
        tokio::task::yield_now().await;
        input_tx
            .send(Input::Key(Key::new(KeyCode::Char('q'))))
            .await
            .unwrap();
    };
    let (result, ()) = tokio::join!(run(&mut screen, ports), quit);
    result.unwrap();

    assert_eq!(screen.tray_items.len(), 1);
    assert!(tray.asked.is_empty());
}

#[tokio::test]
async fn the_loop_ends_when_the_news_stop() {
    let mut screen = TrayScreen::new(vec![]);
    let mut tray = FakeTray::default();
    let (_input_tx, input_rx) = mpsc::channel::<Input>(1);
    let (update_tx, update_rx) = mpsc::channel(1);
    drop(update_tx);
    let mut terminal = Terminal::new(TestBackend::new(10, 3)).unwrap();
    let ports = Ports {
        input: input_rx,
        updates: update_rx,
        terminal: &mut terminal,
        tray: &mut tray,
    };
    run(&mut screen, ports).await.unwrap();
}

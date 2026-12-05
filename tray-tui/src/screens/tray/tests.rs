use super::*;
use crate::ui::input::{Key, KeyCode};

fn make_tray_item(app_id: &str) -> MinimalTrayItem {
    MinimalTrayItem {
        app_id: app_id.to_owned(),
        title: None,
        status: "Active".to_owned(),
        icon_handle: None,
        category: None,
        item_is_menu: false,
        tooltip_title: None,
        tooltip_description: None,
        overlay_icon_handle: None,
        icon_theme_path: None,
        has_pixmap: false,
        overlay_has_pixmap: false,
    }
}

fn make_menu_item(id: u32, label: &str, is_submenu: bool) -> MenuItem {
    MenuItem {
        item_id: id,
        label: label.to_owned(),
        is_submenu,
        enabled: true,
        separator: false,
        checked: None,
        icon_name: None,
        icon_png: None,
        shortcut: None,
    }
}

fn items_app(items: Vec<MinimalTrayItem>) -> TrayScreen {
    TrayScreen::new(items)
}

// ---------------------------------------------------------------------------
// Items view navigation
// ---------------------------------------------------------------------------

#[test]
fn move_down_advances_cursor() {
    let mut app = items_app(vec![make_tray_item("a"), make_tray_item("b")]);
    app.move_down();
    assert_eq!(app.items_cursor, 1);
}

#[test]
fn move_down_clamps_at_last() {
    let mut app = items_app(vec![make_tray_item("a"), make_tray_item("b")]);
    app.items_cursor = 1;
    app.move_down();
    assert_eq!(app.items_cursor, 1);
}

#[test]
fn move_up_decrements_cursor() {
    let mut app = items_app(vec![make_tray_item("a"), make_tray_item("b")]);
    app.items_cursor = 1;
    app.move_up();
    assert_eq!(app.items_cursor, 0);
}

#[test]
fn move_up_clamps_at_zero() {
    let mut app = items_app(vec![make_tray_item("a")]);
    app.move_up();
    assert_eq!(app.items_cursor, 0);
}

#[test]
fn move_down_on_empty_list_does_not_panic() {
    let mut app = items_app(vec![]);
    app.move_down();
    assert_eq!(app.items_cursor, 0);
}

// ---------------------------------------------------------------------------
// go_back
// ---------------------------------------------------------------------------

#[test]
fn go_back_from_items_is_noop() {
    let mut app = items_app(vec![]);
    app.go_back();
    assert!(matches!(app.view, View::Items));
}

#[test]
fn go_back_from_single_menu_level_returns_to_items() {
    let mut app = items_app(vec![]);
    app.view = View::Menu {
        app_id: "org.nm".to_owned(),
        stack: vec![MenuLevel {
            submenu_id: None,
            label: None,
            items: vec![],
            cursor: 0,
        }],
    };
    app.go_back();
    assert!(matches!(app.view, View::Items));
}

#[test]
fn go_back_from_two_menu_levels_pops_one() {
    let mut app = items_app(vec![]);
    app.view = View::Menu {
        app_id: "org.nm".to_owned(),
        stack: vec![
            MenuLevel {
                submenu_id: None,
                label: None,
                items: vec![],
                cursor: 0,
            },
            MenuLevel {
                submenu_id: Some(1),
                label: None,
                items: vec![],
                cursor: 0,
            },
        ],
    };
    app.go_back();
    match &app.view {
        View::Menu { stack, .. } => assert_eq!(stack.len(), 1),
        View::Items => panic!("expected menu view after go_back from depth 2"),
    }
}

// ---------------------------------------------------------------------------
// Menu view navigation
// ---------------------------------------------------------------------------

#[test]
fn move_down_in_menu_advances_cursor() {
    let mut app = items_app(vec![]);
    app.view = View::Menu {
        app_id: "org.nm".to_owned(),
        stack: vec![MenuLevel {
            submenu_id: None,
            label: None,
            items: vec![make_menu_item(1, "A", false), make_menu_item(2, "B", false)],
            cursor: 0,
        }],
    };
    app.move_down();
    match &app.view {
        View::Menu { stack, .. } => assert_eq!(stack[0].cursor, 1),
        View::Items => panic!("expected menu view"),
    }
}

#[test]
fn move_down_in_menu_clamps_at_last() {
    let mut app = items_app(vec![]);
    app.view = View::Menu {
        app_id: "org.nm".to_owned(),
        stack: vec![MenuLevel {
            submenu_id: None,
            label: None,
            items: vec![make_menu_item(1, "A", false)],
            cursor: 0,
        }],
    };
    app.move_down();
    match &app.view {
        View::Menu { stack, .. } => assert_eq!(stack[0].cursor, 0),
        View::Items => panic!("expected menu view"),
    }
}

#[test]
fn move_up_in_menu_decrements_cursor() {
    let mut app = items_app(vec![]);
    app.view = View::Menu {
        app_id: "org.nm".to_owned(),
        stack: vec![MenuLevel {
            submenu_id: None,
            label: None,
            items: vec![make_menu_item(1, "A", false), make_menu_item(2, "B", false)],
            cursor: 1,
        }],
    };
    app.move_up();
    match &app.view {
        View::Menu { stack, .. } => assert_eq!(stack[0].cursor, 0),
        View::Items => panic!("expected menu view"),
    }
}

// ---------------------------------------------------------------------------
// compute_action
// ---------------------------------------------------------------------------

#[test]
fn compute_action_nothing_on_empty_items() {
    let app = items_app(vec![]);
    assert!(matches!(app.compute_action(), Action::Nothing));
}

#[test]
fn compute_action_primary_activate_for_item() {
    // A regular (non-menu-only) item should fire PrimaryActivate on Enter.
    let app = items_app(vec![make_tray_item("org.nm")]);
    match app.compute_action() {
        Action::PrimaryActivate(id) => assert_eq!(id, "org.nm"),
        other => panic!("expected PrimaryActivate, got {other:?}"),
    }
}

#[test]
fn compute_action_open_menu_for_menu_only_item() {
    // A menu-only item should open the menu on Enter.
    let mut item = make_tray_item("org.menuapp");
    item.item_is_menu = true;
    let app = items_app(vec![item]);
    match app.compute_action() {
        Action::OpenMenu(id) => assert_eq!(id, "org.menuapp"),
        other => panic!("expected OpenMenu, got {other:?}"),
    }
}

#[test]
fn compute_action_activate_for_leaf_menu_item() {
    let mut app = items_app(vec![]);
    app.view = View::Menu {
        app_id: "org.nm".to_owned(),
        stack: vec![MenuLevel {
            submenu_id: None,
            label: None,
            items: vec![make_menu_item(5, "Enable", false)],
            cursor: 0,
        }],
    };
    match app.compute_action() {
        Action::Activate { app_id, item_id } => {
            assert_eq!(app_id, "org.nm");
            assert_eq!(item_id, 5);
        }
        other => panic!("expected Activate, got {other:?}"),
    }
}

#[test]
fn compute_action_open_submenu_for_submenu_item() {
    let mut app = items_app(vec![]);
    app.view = View::Menu {
        app_id: "org.nm".to_owned(),
        stack: vec![MenuLevel {
            submenu_id: None,
            label: None,
            items: vec![make_menu_item(3, "Wi-Fi", true)],
            cursor: 0,
        }],
    };
    match app.compute_action() {
        Action::OpenSubmenu {
            app_id, item_id, ..
        } => {
            assert_eq!(app_id, "org.nm");
            assert_eq!(item_id, 3);
        }
        other => panic!("expected OpenSubmenu, got {other:?}"),
    }
}

// ---------------------------------------------------------------------------
// items cursor clamping on tray update
// ---------------------------------------------------------------------------

#[test]
fn items_cursor_clamped_when_list_shrinks() {
    let mut app = items_app(vec![
        make_tray_item("a"),
        make_tray_item("b"),
        make_tray_item("c"),
    ]);
    app.items_cursor = 2;
    app.apply_update(Update::Items(vec![make_tray_item("a")]));
    assert_eq!(app.items_cursor, 0);
}

#[test]
fn cursor_follows_its_item_when_others_come_and_go() {
    let mut app = items_app(vec![make_tray_item("a"), make_tray_item("b")]);
    app.items_cursor = 1; // on "b"
    app.apply_update(Update::Items(vec![
        make_tray_item("new"),
        make_tray_item("a"),
        make_tray_item("b"),
    ]));
    assert_eq!(app.items_cursor, 2);
    app.apply_update(Update::Items(vec![make_tray_item("b")]));
    assert_eq!(app.items_cursor, 0);
}

#[test]
fn open_menu_closes_when_its_item_leaves() {
    let mut app = items_app(vec![make_tray_item("a"), make_tray_item("b")]);
    app.view = View::Menu {
        app_id: "a".into(),
        stack: vec![MenuLevel {
            submenu_id: None,
            label: None,
            items: vec![make_menu_item(1, "Quit", false)],
            cursor: 0,
        }],
    };
    app.apply_update(Update::Items(vec![make_tray_item("b")]));
    assert!(matches!(app.view, View::Items));
    assert!(app.status_msg.as_deref().unwrap().contains("left the tray"));
}

#[test]
fn disconnect_is_shown_until_items_arrive_again() {
    let mut app = items_app(vec![make_tray_item("a")]);
    app.apply_update(Update::Disconnected("connection closed".into()));
    assert!(app.disconnected.is_some());
    let screen = render(&app);
    assert!(screen.contains("trayd unreachable"), "{screen}");
    app.apply_update(Update::Items(vec![make_tray_item("a")]));
    assert!(app.disconnected.is_none());
}

fn render(app: &TrayScreen) -> String {
    let mut terminal = ratatui::Terminal::new(ratatui::backend::TestBackend::new(70, 10)).unwrap();
    terminal
        .draw(|f| view::draw(f, &view_model::build(app)))
        .unwrap();
    let buffer = terminal.backend().buffer();
    buffer
        .content()
        .chunks(buffer.area.width as usize)
        .map(|row| row.iter().map(|c| c.symbol()).collect::<String>() + "\n")
        .collect()
}

// ---------------------------------------------------------------------------
// Menu rows: separators, disabled rows, toggles, title
// ---------------------------------------------------------------------------

fn menu_app(items: Vec<MenuItem>) -> TrayScreen {
    let mut app = items_app(vec![MinimalTrayItem {
        title: Some("Network".into()),
        ..make_tray_item("org.nm")
    }]);
    app.view = View::Menu {
        app_id: "org.nm".into(),
        stack: vec![MenuLevel::new(None, None, items)],
    };
    app
}

fn separator(id: u32) -> MenuItem {
    MenuItem {
        separator: true,
        ..make_menu_item(id, "", false)
    }
}

fn cursor(app: &TrayScreen) -> usize {
    match &app.view {
        View::Menu { stack, .. } => stack.last().unwrap().cursor,
        View::Items => panic!("not in a menu"),
    }
}

#[test]
fn cursor_skips_separators() {
    let mut app = menu_app(vec![
        separator(1),
        make_menu_item(2, "Open", false),
        separator(3),
        make_menu_item(4, "Quit", false),
        separator(5),
    ]);
    assert_eq!(cursor(&app), 1, "starts on the first real row");
    app.move_down();
    assert_eq!(cursor(&app), 3);
    app.move_down();
    assert_eq!(cursor(&app), 3, "no real row below");
    app.move_up();
    assert_eq!(cursor(&app), 1);
    app.move_up();
    assert_eq!(cursor(&app), 1, "no real row above");
}

#[test]
fn disabled_rows_are_not_activated() {
    let app = menu_app(vec![MenuItem {
        enabled: false,
        ..make_menu_item(7, "Connect", false)
    }]);
    assert!(matches!(app.compute_action(), Action::Disabled(ref l) if l == "Connect"));
}

#[test]
fn menu_shows_title_toggles_and_separators() {
    let app = menu_app(vec![
        MenuItem {
            checked: Some(true),
            ..make_menu_item(1, "Wi-Fi", false)
        },
        separator(2),
        make_menu_item(3, "VPN", true),
    ]);
    let screen = render(&app);
    assert!(screen.contains("Network"), "{screen}");
    assert!(!screen.contains("org.nm"), "{screen}");
    assert!(screen.contains("[x] Wi-Fi"), "{screen}");
    assert!(screen.contains("───"), "{screen}");
    assert!(screen.contains("VPN ▶"), "{screen}");
}

#[test]
fn menu_rows_show_their_shortcut() {
    let app = menu_app(vec![MenuItem {
        shortcut: Some("Control+S".into()),
        ..make_menu_item(1, "Save", false)
    }]);
    let screen = render(&app);
    let row = screen
        .lines()
        .find(|l| l.contains("Save"))
        .expect("row drawn");
    assert!(row.contains("Save  Control+S"), "{screen}");
}

// ---------------------------------------------------------------------------
// Keys and the daemon's answers
// ---------------------------------------------------------------------------

#[test]
fn q_and_ctrl_c_quit_and_other_keys_carry_on() {
    let mut app = items_app(vec![make_tray_item("a"), make_tray_item("b")]);
    assert_eq!(app.key(Key::new(KeyCode::Char('q'))), Step::Quit);
    assert_eq!(app.key(Key::ctrl(KeyCode::Char('c'))), Step::Quit);
    assert_eq!(app.key(Key::new(KeyCode::Char('c'))), Step::Continue);
    // Control doesn't change the other keys.
    assert_eq!(app.key(Key::ctrl(KeyCode::Char('j'))), Step::Continue);
    assert_eq!(app.items_cursor, 1);
}

#[test]
fn enter_asks_to_activate_an_item_and_m_asks_for_its_menu() {
    let mut app = items_app(vec![make_tray_item("a")]);
    assert_eq!(
        app.key(Key::new(KeyCode::Enter)),
        Step::Ask(Request::Activate {
            app_id: "a".into(),
            item_id: 0,
            row: false
        })
    );
    assert_eq!(
        app.key(Key::new(KeyCode::Char('m'))),
        Step::Ask(Request::Menu {
            app_id: "a".into(),
            submenu: None
        })
    );
}

#[test]
fn a_menu_opens_a_submenu_goes_on_top_and_an_activated_row_closes_it() {
    let mut app = items_app(vec![make_tray_item("a")]);
    let top = Request::Menu {
        app_id: "a".into(),
        submenu: None,
    };
    app.answered(
        top,
        Ok(Answer::Menu(vec![
            make_menu_item(1, "Open", false),
            make_menu_item(2, "More", true),
        ])),
    );
    app.move_down();
    let sub = app.key(Key::new(KeyCode::Enter));
    let Step::Ask(sub) = sub else {
        panic!("{sub:?}")
    };
    assert_eq!(
        sub,
        Request::Menu {
            app_id: "a".into(),
            submenu: Some((2, "More".into()))
        }
    );
    app.answered(
        sub,
        Ok(Answer::Menu(vec![make_menu_item(3, "Inner", false)])),
    );
    match &app.view {
        View::Menu { stack, .. } => assert_eq!(stack.len(), 2),
        View::Items => panic!("the menu closed"),
    }

    let Step::Ask(row) = app.key(Key::new(KeyCode::Enter)) else {
        panic!("no request")
    };
    app.answered(row, Ok(Answer::Done));
    assert!(matches!(app.view, View::Items));
}

#[test]
fn a_failure_is_shown_until_the_next_key() {
    let mut app = items_app(vec![make_tray_item("a")]);
    app.answered(
        Request::Activate {
            app_id: "a".into(),
            item_id: 0,
            row: false,
        },
        Err("IPC error: NOT_FOUND: a not found".into()),
    );
    assert_eq!(
        app.status_msg.as_deref(),
        Some("Error: IPC error: NOT_FOUND: a not found")
    );
    app.key(Key::new(KeyCode::Down));
    assert_eq!(app.status_msg, None);
}

#[test]
fn a_disabled_row_says_so() {
    let mut app = menu_app(vec![MenuItem {
        enabled: false,
        ..make_menu_item(7, "Connect", false)
    }]);
    assert_eq!(app.key(Key::new(KeyCode::Enter)), Step::Continue);
    assert_eq!(app.status_msg.as_deref(), Some("\"Connect\" is disabled"));
}

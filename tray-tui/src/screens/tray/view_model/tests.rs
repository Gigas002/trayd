use super::*;
use crate::screens::tray::MenuLevel;
use crate::testing::{item, row};

#[test]
fn items_show_their_name_badge_status_and_tip() {
    let screen = TrayScreen::new(vec![
        trayd_app::protocol::MinimalTrayItem {
            title: Some("Network".into()),
            item_is_menu: true,
            tooltip_description: Some("Connected".into()),
            ..item("org.nm")
        },
        item("org.vol"),
    ]);
    let BodyVm::Items(list) = build(&screen).body else {
        panic!("not the items")
    };
    assert_eq!(list.selected, Some(0));
    assert_eq!(list.rows[0].text, "Network  [⊞]  [Active]");
    assert_eq!(list.rows[0].tip.as_deref(), Some("Connected"));
    assert_eq!(list.rows[1].text, "org.vol  [Active]");
    assert_eq!(list.rows[1].tip, None);
}

#[test]
fn an_empty_tray_selects_nothing() {
    let BodyVm::Items(list) = build(&TrayScreen::new(vec![])).body else {
        panic!("not the items")
    };
    assert_eq!(list.selected, None);
}

#[test]
fn a_menu_is_titled_by_its_path_and_marks_its_rows() {
    let mut screen = TrayScreen::new(vec![item("org.nm")]);
    screen.view = View::Menu {
        app_id: "org.nm".into(),
        stack: vec![
            MenuLevel::new(None, None, vec![row(1, "VPN", true)]),
            MenuLevel::new(
                Some(1),
                Some("VPN".into()),
                vec![
                    trayd_app::protocol::MenuItem {
                        checked: Some(false),
                        shortcut: Some("Control+V".into()),
                        ..row(2, "Work", false)
                    },
                    trayd_app::protocol::MenuItem {
                        separator: true,
                        ..row(3, "", false)
                    },
                    trayd_app::protocol::MenuItem {
                        enabled: false,
                        ..row(4, "More", true)
                    },
                ],
            ),
        ],
    };
    let BodyVm::Menu(menu) = build(&screen).body else {
        panic!("not a menu")
    };
    assert_eq!(menu.title, " org.nm › VPN ");
    assert_eq!(
        menu.rows,
        [
            MenuRowVm::Row {
                text: "[ ] Work".into(),
                shortcut: Some("Control+V".into()),
                enabled: true
            },
            MenuRowVm::Separator,
            MenuRowVm::Row {
                text: "More ▶".into(),
                shortcut: None,
                enabled: false
            },
        ]
    );
}

#[test]
fn the_status_line_prefers_a_message_then_the_daemon_s_absence_then_the_keys() {
    let mut screen = TrayScreen::new(vec![]);
    assert_eq!(build(&screen).status.tone, Tone::Hint);
    assert!(
        build(&screen)
            .status
            .text
            .starts_with("j/k: navigate  Enter: activate")
    );

    screen.disconnected = Some("refused".into());
    assert_eq!(
        build(&screen).status,
        StatusVm {
            text: "trayd unreachable, retrying… (refused)".into(),
            tone: Tone::Warning
        }
    );

    screen.status_msg = Some("Error: boom".into());
    assert_eq!(build(&screen).status.tone, Tone::Error);
}

#[test]
fn a_menu_without_levels_shows_nothing() {
    let mut screen = TrayScreen::new(vec![]);
    screen.view = View::Menu {
        app_id: "a".into(),
        stack: vec![],
    };
    assert_eq!(build(&screen).body, BodyVm::Empty);
}

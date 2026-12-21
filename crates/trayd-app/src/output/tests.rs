use super::*;

fn item(app_id: &str) -> MinimalTrayItem {
    MinimalTrayItem {
        app_id: app_id.into(),
        title: None,
        status: "Passive".into(),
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

#[test]
fn a_plain_item_prints_item_is_menu_unlike_the_wire() {
    assert_eq!(
        items_line(&[item("b")]),
        r#"[{"app_id":"b","status":"Passive","item_is_menu":false}]"#
    );
}

#[test]
fn every_field_prints_in_the_wire_s_order() {
    let full = MinimalTrayItem {
        title: Some("T".into()),
        icon_handle: Some("i".into()),
        category: Some("Communications".into()),
        item_is_menu: true,
        tooltip_title: Some("tt".into()),
        tooltip_description: Some("td".into()),
        overlay_icon_handle: Some("o".into()),
        icon_theme_path: Some("/p".into()),
        has_pixmap: true,
        overlay_has_pixmap: true,
        ..item("a")
    };
    assert_eq!(
        items_line(&[full]),
        r#"[{"app_id":"a","title":"T","status":"Passive","icon_handle":"i","category":"Communications","item_is_menu":true,"tooltip_title":"tt","tooltip_description":"td","overlay_icon_handle":"o","icon_theme_path":"/p","has_pixmap":true,"overlay_has_pixmap":true}]"#
    );
}

#[test]
fn pretty_output_is_indented() {
    assert_eq!(
        items_pretty(&[item("b")]),
        "[\n  {\n    \"app_id\": \"b\",\n    \"status\": \"Passive\",\n    \"item_is_menu\": false\n  }\n]"
    );
    assert_eq!(items_pretty(&[]), "[]");
}

/// Titles and tooltips come from other applications. Printed as JSON, their control
/// characters are escaped, so a title can't send escape sequences to the terminal.
#[test]
fn control_characters_in_an_item_s_text_are_escaped() {
    let mut hostile = item("a\u{1b}[2J");
    hostile.title = Some("\u{1b}]0;owned\u{7}".into());
    for printed in [items_line(&[hostile.clone()]), items_pretty(&[hostile])] {
        assert!(
            !printed.chars().any(|c| c.is_control() && c != '\n'),
            "{printed:?}"
        );
        assert!(printed.contains(r"\u001b]0;owned\u0007"), "{printed:?}");
    }
}

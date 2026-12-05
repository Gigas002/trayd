use super::*;

#[tokio::test]
async fn codec_roundtrip_request() {
    let req = IpcRequest::new(Cmd::GetMenu {
        app_id: "foo".into(),
        submenu_id: Some(3),
    });
    let json = serde_json::to_string(&req).unwrap();
    let decoded: IpcRequest = serde_json::from_str(&json).unwrap();
    assert!(
        matches!(decoded.cmd, Cmd::GetMenu { ref app_id, submenu_id: Some(3) } if app_id == "foo")
    );
}

#[tokio::test]
async fn codec_roundtrip_response_pong() {
    let resp = IpcResponse::ok(OkPayload::Pong);
    let json = serde_json::to_string(&resp).unwrap();
    let decoded: IpcResponse = serde_json::from_str(&json).unwrap();
    assert!(matches!(decoded, IpcResponse::Ok(ref ok) if ok.payload == OkPayload::Pong));
}

#[tokio::test]
async fn codec_roundtrip_error_response() {
    let resp = IpcResponse::err(ErrorCode::NotFound, "no items");
    let json = serde_json::to_string(&resp).unwrap();
    assert!(json.contains("NOT_FOUND"));
    let decoded: IpcResponse = serde_json::from_str(&json).unwrap();
    assert!(matches!(decoded, IpcResponse::Err(_)));
}

#[tokio::test]
async fn golden_get_menu_request_fixture() {
    // top-level (submenu_id = null)
    let req_line = r#"{"v":1,"cmd":"get_menu","app_id":"org.example.App","submenu_id":null}"#;
    let req: IpcRequest = serde_json::from_str(req_line).unwrap();
    assert!(
        matches!(req.cmd, Cmd::GetMenu { ref app_id, submenu_id: None } if app_id == "org.example.App")
    );

    // submenu (submenu_id = 2)
    let req_sub = r#"{"v":1,"cmd":"get_menu","app_id":"org.example.App","submenu_id":2}"#;
    let req_sub: IpcRequest = serde_json::from_str(req_sub).unwrap();
    assert!(
        matches!(req_sub.cmd, Cmd::GetMenu { ref app_id, submenu_id: Some(2) } if app_id == "org.example.App")
    );
}

#[tokio::test]
async fn golden_menu_response_fixture() {
    let resp_line = r#"{"v":1,"type":"menu","app_id":"org.example.App","items":[{"item_id":1,"label":"Action","is_submenu":false},{"item_id":2,"label":"Submenu","is_submenu":true}]}"#;
    let resp: IpcResponse = serde_json::from_str(resp_line).unwrap();
    match resp {
        IpcResponse::Ok(ok) => match &ok.payload {
            OkPayload::Menu { app_id, items } => {
                assert_eq!(app_id, "org.example.App");
                assert_eq!(items.len(), 2);
                assert_eq!(items[0].item_id, 1);
                assert_eq!(items[0].label, "Action");
                assert!(!items[0].is_submenu);
                assert!(items[1].is_submenu);
                // Fields added later default to a plain, enabled row.
                assert!(items[0].enabled && !items[0].separator);
                assert_eq!(items[0].checked, None);
            }
            other => panic!("expected Menu payload, got: {other:?}"),
        },
        IpcResponse::Err(e) => panic!("expected Ok, got error: {:?}", e.error),
    }
}

#[tokio::test]
async fn golden_get_pixmap_response_fixture() {
    let resp_line = r#"{"v":1,"type":"pixmap","app_id":"org.example.App","size":22,"width":22,"height":22,"data":""}"#;
    let resp: IpcResponse = serde_json::from_str(resp_line).unwrap();
    match resp {
        IpcResponse::Ok(ok) => match &ok.payload {
            OkPayload::Pixmap {
                app_id,
                size,
                width,
                height,
                data,
            } => {
                assert_eq!(app_id, "org.example.App");
                assert_eq!(*size, 22);
                assert_eq!(*width, 22);
                assert_eq!(*height, 22);
                assert_eq!(data, "");
            }
            other => panic!("expected Pixmap payload, got: {other:?}"),
        },
        IpcResponse::Err(e) => panic!("expected Ok, got error: {:?}", e.error),
    }
}

#[tokio::test]
async fn golden_ping_fixture() {
    let req_line = r#"{"v":1,"cmd":"ping"}"#;
    let resp_line = r#"{"v":1,"type":"pong"}"#;

    let req: IpcRequest = serde_json::from_str(req_line).unwrap();
    assert!(matches!(req.cmd, Cmd::Ping));

    let resp: IpcResponse = serde_json::from_str(resp_line).unwrap();
    assert!(matches!(resp, IpcResponse::Ok(ref ok) if ok.payload == OkPayload::Pong));
}

#[tokio::test]
async fn minimal_tray_item_item_is_menu_omitted_when_false() {
    let item = MinimalTrayItem {
        app_id: "org.example.App".into(),
        title: Some("Example App".into()),
        status: "Active".into(),
        icon_handle: Some("example-app".into()),
        category: Some("ApplicationStatus".into()),
        item_is_menu: false,
        tooltip_title: None,
        tooltip_description: None,
        overlay_icon_handle: None,
        icon_theme_path: None,
        has_pixmap: false,
        overlay_has_pixmap: false,
    };
    let json = serde_json::to_string(&item).unwrap();
    assert!(
        !json.contains("item_is_menu"),
        "item_is_menu must be omitted when false; got: {json}"
    );
    assert!(
        json.contains("ApplicationStatus"),
        "category must be present; got: {json}"
    );
}

#[tokio::test]
async fn minimal_tray_item_item_is_menu_present_when_true() {
    let item = MinimalTrayItem {
        app_id: "org.example.MenuApp".into(),
        title: Some("Menu App".into()),
        status: "Active".into(),
        icon_handle: None,
        category: None,
        item_is_menu: true,
        tooltip_title: Some("Menu App Tooltip".into()),
        tooltip_description: Some("A tooltip description".into()),
        overlay_icon_handle: Some("overlay-badge".into()),
        icon_theme_path: None,
        has_pixmap: false,
        overlay_has_pixmap: false,
    };
    let json = serde_json::to_string(&item).unwrap();
    assert!(
        json.contains(r#""item_is_menu":true"#),
        "item_is_menu must be present when true; got: {json}"
    );
    assert!(
        json.contains(r#""tooltip_title":"Menu App Tooltip""#),
        "tooltip_title must be present; got: {json}"
    );
    assert!(
        json.contains(r#""tooltip_description":"A tooltip description""#),
        "tooltip_description must be present; got: {json}"
    );
    assert!(
        json.contains(r#""overlay_icon_handle":"overlay-badge""#),
        "overlay_icon_handle must be present; got: {json}"
    );
}

#[test]
fn item_method_requests_parse_with_defaults() {
    let parse = |line: &str| serde_json::from_str::<IpcRequest>(line).unwrap().cmd;
    assert_eq!(
        parse(r#"{"v":1,"cmd":"secondary_activate","app_id":"a"}"#),
        Cmd::SecondaryActivate {
            app_id: "a".into(),
            x: 0,
            y: 0
        }
    );
    assert_eq!(
        parse(r#"{"v":1,"cmd":"scroll","app_id":"a","delta":3}"#),
        Cmd::Scroll {
            app_id: "a".into(),
            delta: 3,
            orientation: Orientation::Vertical
        }
    );
    assert_eq!(
        parse(r#"{"v":1,"cmd":"scroll","app_id":"a","delta":-3,"orientation":"horizontal"}"#),
        Cmd::Scroll {
            app_id: "a".into(),
            delta: -3,
            orientation: Orientation::Horizontal
        }
    );
    assert_eq!(
        parse(r#"{"v":1,"cmd":"context_menu","app_id":"a","x":1,"y":2}"#),
        Cmd::ContextMenu {
            app_id: "a".into(),
            x: 1,
            y: 2
        }
    );
}

#[test]
fn icon_theme_path_is_sent_only_when_set() {
    let mut item: MinimalTrayItem =
        serde_json::from_str(r#"{"app_id":"a","status":"Active"}"#).unwrap();
    assert_eq!(item.icon_theme_path, None);
    assert!(
        !serde_json::to_string(&item)
            .unwrap()
            .contains("icon_theme_path")
    );
    item.icon_theme_path = Some("/opt/app/icons".into());
    assert!(
        serde_json::to_string(&item)
            .unwrap()
            .contains(r#""icon_theme_path":"/opt/app/icons""#)
    );
}

#[test]
fn get_pixmap_asks_for_the_normal_icon_unless_told_otherwise() {
    let parse = |line: &str| serde_json::from_str::<IpcRequest>(line).unwrap().cmd;
    assert!(matches!(
        parse(r#"{"v":1,"cmd":"get_pixmap","app_id":"a","size":22}"#),
        Cmd::GetPixmap {
            icon: PixmapIcon::Normal,
            ..
        }
    ));
    assert!(matches!(
        parse(r#"{"v":1,"cmd":"get_pixmap","app_id":"a","size":22,"icon":"overlay"}"#),
        Cmd::GetPixmap {
            icon: PixmapIcon::Overlay,
            ..
        }
    ));
}

#[test]
fn pixmap_flags_are_sent_only_when_true() {
    let mut item: MinimalTrayItem =
        serde_json::from_str(r#"{"app_id":"a","status":"Active"}"#).unwrap();
    assert!(!serde_json::to_string(&item).unwrap().contains("pixmap"));
    item.has_pixmap = true;
    item.overlay_has_pixmap = true;
    let json = serde_json::to_string(&item).unwrap();
    assert!(json.contains(r#""has_pixmap":true"#), "{json}");
    assert!(json.contains(r#""overlay_has_pixmap":true"#), "{json}");
}

/// A plain row keeps the shape it had before rows carried state; a row's state shows
/// only when it isn't the default.
#[test]
fn menu_rows_omit_default_state() {
    let row = |id, label: &str| MenuItem {
        item_id: id,
        label: label.into(),
        is_submenu: false,
        enabled: true,
        separator: false,
        checked: None,
        icon_name: None,
        icon_png: None,
        shortcut: None,
    };
    let json = |row: MenuItem| serde_json::to_string(&row).unwrap();

    assert_eq!(
        json(row(1, "Open")),
        r#"{"item_id":1,"label":"Open","is_submenu":false}"#
    );
    assert_eq!(
        json(MenuItem {
            separator: true,
            ..row(2, "")
        }),
        r#"{"item_id":2,"label":"","is_submenu":false,"separator":true}"#
    );
    assert_eq!(
        json(MenuItem {
            enabled: false,
            checked: Some(true),
            ..row(3, "Mute")
        }),
        r#"{"item_id":3,"label":"Mute","is_submenu":false,"enabled":false,"checked":true}"#
    );
}

#[test]
fn error_codes_print_as_on_the_wire() {
    for code in [
        ErrorCode::InvalidRequest,
        ErrorCode::NotFound,
        ErrorCode::BusFailed,
        ErrorCode::InvalidAppId,
        ErrorCode::NotImplemented,
    ] {
        assert_eq!(serde_json::to_string(&code).unwrap(), format!("\"{code}\""));
    }
}

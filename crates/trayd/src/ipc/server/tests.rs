use std::time::Duration;

use tokio::io::BufReader;
use tokio::net::UnixStream;

use trayd_app::codec;
use trayd_app::protocol::{Cmd, IpcRequest, IpcResponse, MenuItem, OkPayload};

use super::IpcServer;

/// A private `dbus-daemon` plus an `IpcServer` on a temp socket, torn down on
/// drop.  The private bus keeps these tests away from the desktop session,
/// where the host would compete with the user's tray for the watcher name.
struct Server {
    bus: std::process::Child,
    host: trayd_core::TrayHost,
    handle: tokio::task::JoinHandle<()>,
    path: std::path::PathBuf,
}

impl Drop for Server {
    fn drop(&mut self) {
        self.handle.abort();
        let _ = std::fs::remove_file(&self.path);
        let _ = self.bus.kill();
        let _ = self.bus.wait();
    }
}

/// Start a private bus and a server on it; `None` (test skipped) when
/// `dbus-daemon` is not installed.
async fn start_server(tag: &str) -> Option<Server> {
    use std::io::BufRead;

    let mut bus = match std::process::Command::new("dbus-daemon")
        .args(["--session", "--nofork", "--print-address=1"])
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::null())
        .spawn()
    {
        Ok(c) => c,
        Err(e) => {
            eprintln!("skipping: cannot run dbus-daemon: {e}");
            return None;
        }
    };
    let mut address = String::new();
    std::io::BufReader::new(bus.stdout.take().expect("piped"))
        .read_line(&mut address)
        .expect("read dbus-daemon address");
    let address = address.trim().to_owned();

    let path = std::env::temp_dir().join(format!("trayd-test-{}-{}.sock", tag, std::process::id()));
    let host = trayd_core::TrayHost::start_on(&address)
        .await
        .expect("start host on the private bus");
    let server = IpcServer::new(&path, host.clone());
    let handle = tokio::spawn(async move {
        let _ = server.run().await;
    });
    tokio::time::sleep(Duration::from_millis(20)).await;
    Some(Server {
        bus,
        host,
        handle,
        path,
    })
}

async fn connect(
    path: &std::path::Path,
) -> (
    tokio::io::BufReader<tokio::net::unix::OwnedReadHalf>,
    tokio::net::unix::OwnedWriteHalf,
) {
    let stream = UnixStream::connect(path).await.unwrap();
    let (r, w) = stream.into_split();
    (BufReader::new(r), w)
}

#[tokio::test]
async fn ping_returns_pong() {
    let Some(srv) = start_server("ping").await else {
        return;
    };

    let (mut r, mut w) = connect(&srv.path).await;
    codec::write_request(&mut w, &IpcRequest::new(Cmd::Ping))
        .await
        .unwrap();
    let resp = codec::read_response(&mut r).await.unwrap().unwrap();

    assert!(matches!(resp, IpcResponse::Ok(ref ok) if ok.payload == OkPayload::Pong));
}

#[tokio::test]
async fn get_items_returns_list() {
    let Some(srv) = start_server("items").await else {
        return;
    };

    let (mut r, mut w) = connect(&srv.path).await;
    codec::write_request(&mut w, &IpcRequest::new(Cmd::GetItems))
        .await
        .unwrap();
    let resp = codec::read_response(&mut r).await.unwrap().unwrap();

    assert!(
        matches!(resp, IpcResponse::Ok(ref ok) if matches!(&ok.payload, OkPayload::Items { .. }))
    );
}

#[tokio::test]
async fn get_menu_returns_not_found_for_unknown_app() {
    let Some(srv) = start_server("menu").await else {
        return;
    };

    let (mut r, mut w) = connect(&srv.path).await;
    codec::write_request(
        &mut w,
        &IpcRequest::new(Cmd::GetMenu {
            app_id: "org.example.App".into(),
            submenu_id: None,
        }),
    )
    .await
    .unwrap();
    let resp = codec::read_response(&mut r).await.unwrap().unwrap();

    assert!(matches!(resp, IpcResponse::Err(_)));
}

#[tokio::test]
async fn activate_unknown_returns_not_found() {
    let Some(srv) = start_server("activate").await else {
        return;
    };

    let (mut r, mut w) = connect(&srv.path).await;
    codec::write_request(
        &mut w,
        &IpcRequest::new(Cmd::Activate {
            app_id: "org.example.App".into(),
            item_id: 0,
        }),
    )
    .await
    .unwrap();
    let resp = codec::read_response(&mut r).await.unwrap().unwrap();

    assert!(matches!(resp, IpcResponse::Err(_)));
}

#[tokio::test]
async fn get_pixmap_unknown_returns_not_found() {
    let Some(srv) = start_server("pixmap").await else {
        return;
    };

    let (mut r, mut w) = connect(&srv.path).await;
    codec::write_request(
        &mut w,
        &IpcRequest::new(Cmd::GetPixmap {
            app_id: "org.example.App".into(),
            size: 22,
            icon: Default::default(),
        }),
    )
    .await
    .unwrap();
    let resp = codec::read_response(&mut r).await.unwrap().unwrap();

    assert!(matches!(resp, IpcResponse::Err(_)));
}

/// Send raw bytes, then read every reply line until the server closes or
/// 2 s pass.
async fn raw_exchange(path: &std::path::Path, bytes: &[u8]) -> Vec<String> {
    use tokio::io::{AsyncBufReadExt, AsyncWriteExt};
    let (mut r, mut w) = connect(path).await;
    // The server may close mid-write on oversized input.
    let _ = w.write_all(bytes).await;
    let mut lines = Vec::new();
    loop {
        let mut line = String::new();
        match tokio::time::timeout(Duration::from_secs(2), r.read_line(&mut line)).await {
            Ok(Ok(0)) | Ok(Err(_)) | Err(_) => return lines,
            Ok(Ok(_)) => lines.push(line.trim().to_owned()),
        }
    }
}

#[tokio::test]
async fn bad_requests_get_invalid_request_and_the_connection_stays_open() {
    let Some(srv) = start_server("badreq").await else {
        return;
    };
    let lines = raw_exchange(
        &srv.path,
        b"not json\n{\"v\":1,\"cmd\":\"frobnicate\"}\n{\"v\":2,\"cmd\":\"ping\"}\n{\"v\":1,\"cmd\":\"ping\"}\n",
    )
    .await;
    assert_eq!(lines.len(), 4, "{lines:?}");
    for line in &lines[..3] {
        assert!(line.contains("\"INVALID_REQUEST\""), "{line}");
    }
    assert_eq!(lines[3], r#"{"v":1,"type":"pong"}"#);
}

#[tokio::test]
async fn an_oversized_request_is_refused_without_buffering_it() {
    let Some(srv) = start_server("huge").await else {
        return;
    };
    let huge = vec![b'a'; 4 << 20]; // 4 MiB, no newline
    let lines = raw_exchange(&srv.path, &huge).await;
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert!(lines[0].contains("\"INVALID_REQUEST\""), "{}", lines[0]);
}

#[test]
fn prepare_socket_path_replaces_only_sockets() {
    use super::prepare_socket_path;
    let dir = std::env::temp_dir().join(format!("trayd-prep-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();

    let file = dir.join("precious.txt");
    std::fs::write(&file, "keep me").unwrap();
    assert!(prepare_socket_path(&file).is_err());
    assert_eq!(std::fs::read_to_string(&file).unwrap(), "keep me");

    let stale = dir.join("stale.sock");
    drop(std::os::unix::net::UnixListener::bind(&stale).unwrap());
    prepare_socket_path(&stale).unwrap();
    assert!(!stale.exists());

    prepare_socket_path(&dir.join("absent.sock")).unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
}

#[tokio::test]
async fn socket_is_private_to_the_user() {
    use std::os::unix::fs::PermissionsExt;
    let Some(srv) = start_server("mode").await else {
        return;
    };
    let mode = std::fs::metadata(&srv.path).unwrap().permissions().mode();
    assert_eq!(mode & 0o777, 0o600);
}

#[test]
fn menu_rows_carry_their_state() {
    use super::to_menu_item;
    let node = |id, label: &str| trayd_core::MenuNode {
        id,
        label: label.into(),
        enabled: true,
        visible: true,
        icon_name: String::new(),
        icon_data: Vec::new(),
        shortcuts: Vec::new(),
        is_submenu: false,
        is_separator: false,
        toggle_state: None,
        children: Vec::new(),
    };
    // How each field shows on the wire is trayd-app's protocol tests'.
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

    assert_eq!(to_menu_item(node(1, "Open")), row(1, "Open"));
    let mut separator = node(2, "");
    separator.is_separator = true;
    assert_eq!(
        to_menu_item(separator),
        MenuItem {
            separator: true,
            ..row(2, "")
        }
    );
    let mut disabled_toggle = node(3, "Mute");
    disabled_toggle.enabled = false;
    disabled_toggle.toggle_state = Some(true);
    assert_eq!(
        to_menu_item(disabled_toggle),
        MenuItem {
            enabled: false,
            checked: Some(true),
            ..row(3, "Mute")
        }
    );
}

#[tokio::test]
async fn a_subscriber_that_disconnects_is_dropped_without_waiting_for_an_event() {
    use tokio::io::{AsyncBufReadExt, AsyncWriteExt};

    let Some(srv) = start_server("unsub").await else {
        return;
    };
    let wait_count = |n: usize| {
        let host = srv.host.clone();
        async move {
            for _ in 0..3000 {
                if host.subscriber_count() == n {
                    return;
                }
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
            panic!(
                "subscriber count stayed {} (want {n})",
                host.subscriber_count()
            );
        }
    };

    let stream = UnixStream::connect(&srv.path).await.unwrap();
    let (read, mut write) = stream.into_split();
    write
        .write_all(b"{\"v\":1,\"cmd\":\"subscribe\"}\n")
        .await
        .unwrap();
    let mut line = String::new();
    BufReader::new(read).read_line(&mut line).await.unwrap();
    assert!(line.contains("\"type\":\"event\""), "{line}");
    wait_count(1).await;

    // The tray stays quiet: nothing would make a write fail.
    drop(write);
    wait_count(0).await;
}

#[tokio::test]
async fn item_methods_on_an_unknown_app_return_not_found() {
    let Some(srv) = start_server("itemcmds").await else {
        return;
    };
    let lines = raw_exchange(
        &srv.path,
        concat!(
            r#"{"v":1,"cmd":"secondary_activate","app_id":"x.Missing"}"#,
            "\n",
            r#"{"v":1,"cmd":"scroll","app_id":"x.Missing","delta":-1}"#,
            "\n",
            r#"{"v":1,"cmd":"context_menu","app_id":"x.Missing","x":5,"y":6}"#,
            "\n",
        )
        .as_bytes(),
    )
    .await;
    assert_eq!(lines.len(), 3, "{lines:?}");
    for line in &lines {
        assert!(line.contains("NOT_FOUND"), "{line}");
    }
}

#[test]
fn menu_rows_carry_icons_and_shortcuts() {
    use super::{MAX_MENU_ICON_BYTES, format_shortcuts, to_menu_item};
    let mut node = trayd_core::MenuNode {
        id: 4,
        label: "Save".into(),
        enabled: true,
        visible: true,
        icon_name: "document-save".into(),
        icon_data: vec![0x89, b'P', b'N', b'G'],
        shortcuts: vec![vec!["Control".into(), "S".into()]],
        is_submenu: false,
        is_separator: false,
        toggle_state: None,
        children: Vec::new(),
    };
    let row = to_menu_item(node.clone());
    assert_eq!(row.icon_name.as_deref(), Some("document-save"));
    assert_eq!(row.icon_png.as_deref(), Some("iVBORw=="));
    assert_eq!(row.shortcut.as_deref(), Some("Control+S"));

    node.icon_data = vec![0; MAX_MENU_ICON_BYTES + 1];
    assert_eq!(
        to_menu_item(node).icon_png,
        None,
        "oversized icons are dropped"
    );

    assert_eq!(
        format_shortcuts(&[
            vec!["Control".into(), "Q".into()],
            vec![],
            vec!["F2".into()]
        ]),
        Some("Control+Q, F2".into())
    );
    assert_eq!(format_shortcuts(&[]), None);
}

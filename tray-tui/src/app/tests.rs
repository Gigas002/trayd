use super::*;

#[tokio::test]
async fn a_tray_nobody_serves_is_unreachable() {
    let dir = std::env::temp_dir().join(format!("tray-tui-app-{}", std::process::id()));
    let mut tray = SocketTray {
        socket_path: dir.join("trayd.sock"),
    };
    let err = tray.get_menu("a", None).await.unwrap_err();
    assert!(matches!(err, TuiError::DaemonUnreachable(_)), "{err:?}");
    let err = tray.activate("a", 0).await.unwrap_err();
    assert!(matches!(err, TuiError::DaemonUnreachable(_)), "{err:?}");
}

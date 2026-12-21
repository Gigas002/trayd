use std::collections::VecDeque;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::UnixListener;

use super::*;

const ACK: &str = r#"{"v":1,"type":"ack"}"#;
const NOT_FOUND: &str = r#"{"v":1,"error":{"code":"NOT_FOUND","message":"no such item"}}"#;

/// A daemon on a socket of its own that records each request line and answers it with
/// the next scripted line; `CLOSE` hangs up.
struct FakeDaemon {
    path: PathBuf,
    _dir: TempDir,
    requests: Arc<Mutex<Vec<String>>>,
}

/// A directory removed on drop.
struct TempDir(PathBuf);

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

impl FakeDaemon {
    fn start(tag: &str, replies: &[&str]) -> FakeDaemon {
        let dir =
            std::env::temp_dir().join(format!("trayd-app-client-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("trayd.sock");
        let listener = UnixListener::bind(&path).unwrap();
        let replies: VecDeque<String> = replies.iter().map(|r| r.to_string()).collect();
        let requests = Arc::new(Mutex::new(Vec::new()));
        let log = requests.clone();
        tokio::spawn(async move {
            let (stream, _) = listener.accept().await.unwrap();
            let (read, mut write) = stream.into_split();
            let mut reader = BufReader::new(read);
            let mut replies = replies;
            loop {
                let mut line = String::new();
                if reader.read_line(&mut line).await.unwrap_or(0) == 0 {
                    return;
                }
                log.lock().unwrap().push(line.trim_end().to_owned());
                // After `subscribe` every reply goes out at once.
                let all = line.contains("subscribe");
                while let Some(reply) = replies.pop_front() {
                    if reply == "CLOSE" {
                        return;
                    }
                    write
                        .write_all(format!("{reply}\n").as_bytes())
                        .await
                        .unwrap();
                    if !all {
                        break;
                    }
                }
            }
        });
        FakeDaemon {
            path,
            _dir: TempDir(dir),
            requests,
        }
    }

    async fn client(&self) -> IpcClient {
        IpcClient::connect(&self.path).await.unwrap()
    }

    fn requests(&self) -> Vec<String> {
        self.requests.lock().unwrap().clone()
    }
}

#[tokio::test]
async fn a_menu_is_asked_for_with_its_submenu_and_read() {
    let menu = r#"{"v":1,"type":"menu","app_id":"a","items":[{"item_id":1,"label":"Open","is_submenu":false},{"item_id":2,"label":"","is_submenu":false,"separator":true},{"item_id":3,"label":"More","is_submenu":true,"enabled":false,"checked":true,"shortcut":"Control+S"}]}"#;
    let daemon = FakeDaemon::start("menu", &[menu, menu]);
    let mut client = daemon.client().await;

    let rows = client.get_menu("a", None).await.unwrap();
    client.get_menu("a", Some(3)).await.unwrap();

    assert_eq!(
        daemon.requests(),
        [
            r#"{"v":1,"cmd":"get_menu","app_id":"a","submenu_id":null}"#,
            r#"{"v":1,"cmd":"get_menu","app_id":"a","submenu_id":3}"#,
        ]
    );
    let ids: Vec<_> = rows.iter().map(|r| r.item_id).collect();
    assert_eq!(ids, [1, 2, 3]);
    assert!(rows[1].separator);
    assert!(!rows[2].enabled && rows[2].is_submenu);
    assert_eq!(rows[2].checked, Some(true));
    assert_eq!(rows[2].shortcut.as_deref(), Some("Control+S"));
}

#[tokio::test]
async fn the_item_calls_send_their_requests_and_expect_ack() {
    let daemon = FakeDaemon::start("calls", &[ACK, ACK, ACK, ACK, ACK]);
    let mut client = daemon.client().await;

    client.activate("a", 0).await.unwrap();
    client.secondary_activate("a", 1, -2).await.unwrap();
    client
        .scroll("a", -3, Orientation::Horizontal)
        .await
        .unwrap();
    client.scroll("a", 2, Orientation::Vertical).await.unwrap();
    client.context_menu("a", 4, 5).await.unwrap();

    assert_eq!(
        daemon.requests(),
        [
            r#"{"v":1,"cmd":"activate","app_id":"a","item_id":0}"#,
            r#"{"v":1,"cmd":"secondary_activate","app_id":"a","x":1,"y":-2}"#,
            r#"{"v":1,"cmd":"scroll","app_id":"a","delta":-3,"orientation":"horizontal"}"#,
            r#"{"v":1,"cmd":"scroll","app_id":"a","delta":2,"orientation":"vertical"}"#,
            r#"{"v":1,"cmd":"context_menu","app_id":"a","x":4,"y":5}"#,
        ]
    );
}

#[tokio::test]
async fn items_and_pong_are_read() {
    let items = r#"{"v":1,"type":"items","items":[{"app_id":"a","status":"Active","item_is_menu":true},{"app_id":"b","title":"B","status":"Passive"}]}"#;
    let daemon = FakeDaemon::start("items", &[items, r#"{"v":1,"type":"pong"}"#]);
    let mut client = daemon.client().await;

    let items = client.get_items().await.unwrap();
    client.ping().await.unwrap();

    assert_eq!(
        daemon.requests(),
        [r#"{"v":1,"cmd":"get_items"}"#, r#"{"v":1,"cmd":"ping"}"#]
    );
    assert_eq!(items.len(), 2);
    assert!(items[0].item_is_menu);
    assert_eq!(items[1].title.as_deref(), Some("B"));
}

#[tokio::test]
async fn a_subscriber_reads_events_until_the_daemon_goes() {
    let event = r#"{"v":1,"type":"event","event":{"kind":"update","items":[{"app_id":"b","status":"NeedsAttention"}]}}"#;
    let daemon = FakeDaemon::start("subscribe", &[event, "CLOSE"]);
    let mut client = daemon.client().await;

    client.subscribe().await.unwrap();
    let TrayEvent::Update(items) = client.recv_event().await.unwrap();
    let gone = client.recv_event().await.unwrap_err();

    assert_eq!(daemon.requests(), [r#"{"v":1,"cmd":"subscribe"}"#]);
    assert_eq!(items[0].status, "NeedsAttention");
    assert!(matches!(gone, ClientError::Closed), "{gone:?}");
    assert_eq!(gone.to_string(), "connection closed");
}

#[tokio::test]
async fn the_daemon_s_refusal_names_its_code() {
    let daemon = FakeDaemon::start("refusal", &[NOT_FOUND]);
    let err = daemon.client().await.activate("a", 7).await.unwrap_err();

    assert!(
        matches!(
            err,
            ClientError::Daemon {
                code: ErrorCode::NotFound,
                ..
            }
        ),
        "{err:?}"
    );
    assert_eq!(err.to_string(), "NOT_FOUND: no such item");
}

#[tokio::test]
async fn an_answer_to_another_question_is_unexpected() {
    let daemon = FakeDaemon::start("unexpected", &[ACK]);
    let err = daemon.client().await.get_items().await.unwrap_err();

    assert_eq!(
        err.to_string(),
        "unexpected response: OkResponse { v: 1, payload: Ack }"
    );
}

#[tokio::test]
async fn a_line_that_is_no_response_is_a_json_error() {
    let daemon = FakeDaemon::start("garbage", &[r#"{"v":1,"type":"nonsense"}"#]);
    let err = daemon.client().await.get_items().await.unwrap_err();

    assert!(matches!(err, ClientError::Json(_)), "{err:?}");
}

#[tokio::test]
async fn nothing_listening_is_unreachable() {
    let dir =
        TempDir(std::env::temp_dir().join(format!("trayd-app-client-none-{}", std::process::id())));
    let err = IpcClient::connect(&dir.0.join("trayd.sock"))
        .await
        .err()
        .expect("nothing listens");

    assert!(matches!(err, ClientError::Unreachable(_)), "{err:?}");
}

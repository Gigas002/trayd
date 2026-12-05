use tokio::io::BufReader;

use super::*;

#[tokio::test]
async fn codec_rejects_lines_over_the_limit() {
    let mut ok = vec![b' '; MAX_REQUEST_LEN - 30];
    ok.extend_from_slice(b"{\"v\":1,\"cmd\":\"ping\"}\n");
    let mut reader = BufReader::new(&ok[..]);
    assert!(read_request(&mut reader).await.unwrap().is_some());

    let long = vec![b' '; MAX_REQUEST_LEN + 1];
    let mut reader = BufReader::new(&long[..]);
    assert!(read_request(&mut reader).await.is_err());
}

#[tokio::test]
async fn messages_are_one_json_line_each() {
    let mut buf = Vec::new();
    write_request(&mut buf, &IpcRequest::new(crate::protocol::Cmd::Ping))
        .await
        .unwrap();
    assert_eq!(buf, b"{\"v\":1,\"cmd\":\"ping\"}\n");

    let mut reader = BufReader::new(&b"{\"v\":1,\"type\":\"pong\"}\n"[..]);
    assert!(matches!(
        read_response(&mut reader).await.unwrap(),
        Some(IpcResponse::Ok(_))
    ));
    assert!(read_response(&mut reader).await.unwrap().is_none());
}

#[tokio::test]
async fn a_bad_line_and_an_overlong_one_say_why() {
    let mut reader = BufReader::new(&b"not json\n"[..]);
    let err = read_request(&mut reader).await.unwrap_err();
    assert_eq!(
        err.to_string(),
        "json error: expected ident at line 1 column 2"
    );

    let long = vec![b'x'; MAX_REQUEST_LEN + 1];
    let mut reader = BufReader::new(&long[..]);
    let err = read_request(&mut reader).await.unwrap_err();
    assert_eq!(err.to_string(), "request longer than 65536 bytes");
}

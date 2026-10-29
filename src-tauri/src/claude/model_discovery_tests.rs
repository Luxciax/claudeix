use super::*;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::thread;

fn fixture(responses: Vec<&'static str>) -> (String, thread::JoinHandle<Vec<String>>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let handle = thread::spawn(move || {
        let mut requests = Vec::new();
        for response in responses {
            let (mut stream, _) = listener.accept().unwrap();
            stream.set_read_timeout(Some(std::time::Duration::from_secs(5))).unwrap();
            let mut request = Vec::new();
            let mut buf = [0; 1024];
            while !request.ends_with(b"\r\n\r\n") {
                let n = stream.read(&mut buf).unwrap();
                if n == 0 { break; }
                request.extend_from_slice(&buf[..n]);
            }
            requests.push(String::from_utf8(request).unwrap().to_ascii_lowercase());
            stream.write_all(response.as_bytes()).unwrap();
        }
        requests
    });
    (url, handle)
}

fn response(status: &str, body: &str) -> &'static str {
    Box::leak(format!("HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len()).into_boxed_str())
}

fn fetch(url: String, api: &str) -> Result<ModelDiscovery, String> {
    tauri::async_runtime::block_on(claude_models_fetch(url, api.into(), Some("fixture-key".into())))
}

#[test]
fn multi_page_preserves_ids_and_uses_one_auth_header() {
    let (url, handle) = fixture(vec![
        response("200 OK", r#"{"data":[{"id":"models/a","display_name":"A"}],"has_more":true}"#),
        response("200 OK", r#"{"models":[{"id":"b","displayName":"B"}],"has_more":false}"#),
    ]);
    let result = fetch(url, "anthropic-messages").unwrap();
    assert!(result.complete);
    assert_eq!(result.models.iter().map(|m| (&*m.id, m.name.as_deref())).collect::<Vec<_>>(), vec![("models/a", Some("A")), ("b", Some("B"))]);
    let requests = handle.join().unwrap();
    assert!(requests[1].contains("after_id=models%2fa"));
    for request in requests { assert!(request.contains("x-api-key: fixture-key")); assert!(!request.contains("authorization:")); }
}

#[test]
fn bearer_only_and_unknown_completeness() {
    let (url, handle) = fixture(vec![response("200 OK", r#"{"data":[{"id":"x"}]}"#)]);
    assert!(!fetch(url, "anthropic-auth-token").unwrap().complete);
    let request = &handle.join().unwrap()[0];
    assert!(request.contains("authorization: bearer fixture-key"));
    assert!(!request.contains("x-api-key:"));
}

#[test]
fn second_page_failure_is_error() {
    let (url, handle) = fixture(vec![response("200 OK", r#"{"data":[{"id":"a"}],"has_more":true}"#), response("500 Internal Server Error", "failure")]);
    assert!(fetch(url, "anthropic-messages").is_err());
    handle.join().unwrap();
}

#[test]
fn repeated_cursor_and_empty_intermediate_page_fail() {
    let (url, handle) = fixture(vec![response("200 OK", r#"{"data":[{"id":"a"}],"has_more":true,"last_id":"same"}"#), response("200 OK", r#"{"data":[{"id":"b"}],"has_more":true,"last_id":"same"}"#)]);
    assert!(fetch(url, "anthropic-messages").unwrap_err().contains("cursor"));
    handle.join().unwrap();
    let (url, handle) = fixture(vec![response("200 OK", r#"{"data":[],"has_more":true,"last_id":"x"}"#)]);
    assert!(fetch(url, "anthropic-messages").unwrap_err().contains("empty"));
    handle.join().unwrap();
}

#[test]
fn rejects_redirect() {
    let (url, handle) = fixture(vec!["HTTP/1.1 302 Found\r\nLocation: http://127.0.0.1:1/\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"]);
    assert!(fetch(url, "anthropic-messages").is_err());
    handle.join().unwrap();
}

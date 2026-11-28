#![cfg(feature = "http")]

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{HeaderMap, StatusCode};
use serde_json::{Value, json};
use tower::ServiceExt;

async fn post(
    router: &Router,
    body: Value,
    session: Option<&str>,
    host: Option<&str>,
) -> (StatusCode, HeaderMap, Value) {
    let mut builder = axum::http::Request::builder()
        .method("POST")
        .uri("/mcp")
        .header("content-type", "application/json")
        .header("accept", "application/json, text/event-stream")
        .header("host", host.unwrap_or("127.0.0.1:8080"));
    if let Some(session) = session {
        builder = builder.header("mcp-session-id", session);
    }
    let request = builder.body(Body::from(body.to_string())).unwrap();
    let response = router.clone().oneshot(request).await.unwrap();
    let status = response.status();
    let headers = response.headers().clone();
    let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let raw = String::from_utf8_lossy(&bytes);
    let parsed = match (raw.find('{'), raw.rfind('}')) {
        (Some(start), Some(end)) => serde_json::from_str(&raw[start..=end])
            .unwrap_or_else(|error| panic!("not JSON-RPC: {raw} ({error})")),
        _ => Value::Null, // notifications have an empty body
    };
    (status, headers, parsed)
}

fn initialize() -> Value {
    json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "initialize",
        "params": {
            "protocolVersion": "2025-06-18",
            "capabilities": {},
            "clientInfo": {"name": "logcut-http-test", "version": "0.1.0"}
        }
    })
}

async fn session_id(router: &Router) -> String {
    let (status, headers, body) = post(router, initialize(), None, None).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert!(body["result"]["serverInfo"].is_object(), "{body}");
    headers
        .get("mcp-session-id")
        .and_then(|value| value.to_str().ok())
        .expect("initialize must return a session id")
        .to_owned()
}

#[tokio::test]
async fn http_initialize_then_tools_list_with_session() {
    let router = logcut::http::router();
    let session = session_id(&router).await;
    let (status, _, body) = post(
        &router,
        json!({"jsonrpc": "2.0", "method": "notifications/initialized"}),
        Some(&session),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::ACCEPTED, "{body}");

    let (status, _, body) = post(
        &router,
        json!({"jsonrpc": "2.0", "id": 2, "method": "tools/list", "params": {}}),
        Some(&session),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let mut names = body["result"]["tools"]
        .as_array()
        .expect("tools array")
        .iter()
        .map(|tool| tool["name"].as_str().expect("tool name").to_owned())
        .collect::<Vec<_>>();
    names.sort();
    let mut expected = [
        "get_last_crash",
        "slice_build",
        "slice_container",
        "slice_log",
        "slice_service",
        "slice_test",
    ]
    .map(str::to_owned)
    .to_vec();
    expected.sort();
    assert_eq!(names, expected, "{body}");
}

#[tokio::test]
async fn http_accepts_gateway_host_header() {
    let router = logcut::http::router();
    let (status, _, body) = post(&router, initialize(), None, Some("mcprush.com")).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert!(body["result"]["serverInfo"].is_object(), "{body}");
}

#[tokio::test]
async fn http_hosted_tools_return_host_only_errors() {
    let router = logcut::http::router();
    let session = session_id(&router).await;
    for (tool, arguments) in [
        ("slice_container", json!({"container": "anything"})),
        (
            "get_last_crash",
            json!({"workspace_root": "."}),
        ),
    ] {
        let (status, _, body) = post(
            &router,
            json!({
                "jsonrpc": "2.0",
                "id": 3,
                "method": "tools/call",
                "params": {"name": tool, "arguments": arguments}
            }),
            Some(&session),
            None,
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{body}");
        let rendered = body.to_string();
        assert!(
            rendered.contains("requires a local logcut install"),
            "hosted {tool} must refuse: {body}"
        );
    }
}

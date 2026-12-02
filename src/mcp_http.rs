// SPDX-License-Identifier: GPL-3.0-only
//! Stateless Streamable HTTP. Only host-local clients can reach Blackboard.
use super::*;
use axum::{
    Json, Router,
    body::Bytes,
    extract::{DefaultBodyLimit, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::post,
};

pub(super) fn serve(port: u16) -> Result<()> {
    tokio::runtime::Runtime::new()?.block_on(async {
        let listener = tokio::net::TcpListener::bind(("127.0.0.1", port)).await?;
        let address = listener.local_addr()?;
        let app = Router::new()
            .route("/mcp", post(handle))
            .layer(DefaultBodyLimit::max(1024 * 1024))
            .with_state(address.port());
        eprintln!("Chalk MCP listening at http://{address}/mcp");
        axum::serve(listener, app).await?;
        Ok(())
    })
}

async fn handle(State(port): State<u16>, headers: HeaderMap, body: Bytes) -> Response {
    let hosts = [format!("127.0.0.1:{port}"), format!("localhost:{port}")];
    let host = headers.get("host").and_then(|h| h.to_str().ok());
    if !hosts.iter().any(|h| Some(h.as_str()) == host)
        || headers.get_all("origin").iter().any(|origin| {
            !hosts
                .iter()
                .any(|h| origin.as_bytes() == format!("http://{h}").as_bytes())
        })
    {
        return StatusCode::FORBIDDEN.into_response();
    }
    if headers.get("mcp-protocol-version").is_some_and(|v| {
        !matches!(
            v.as_bytes(),
            b"2025-03-26" | b"2025-06-18" | b"2025-11-25" | b"2024-11-05"
        )
    }) {
        return StatusCode::BAD_REQUEST.into_response();
    }
    if !headers
        .get("content-type")
        .and_then(|v| v.to_str().ok())
        .is_some_and(|v| {
            v.split(';')
                .next()
                .is_some_and(|t| t.trim().eq_ignore_ascii_case("application/json"))
        })
    {
        return StatusCode::UNSUPPORTED_MEDIA_TYPE.into_response();
    }
    let invalid = |code, message| {
        (
            StatusCode::BAD_REQUEST,
            Json(json!({"jsonrpc":"2.0","id":null,"error":{"code":code,"message":message}})),
        )
            .into_response()
    };
    let Ok(request) = serde_json::from_slice::<Value>(&body) else {
        return invalid(-32700, "Parse error");
    };
    if request["jsonrpc"] != "2.0"
        || !request["method"].is_string()
        || request
            .get("id")
            .is_some_and(|id| !id.is_number() && !id.is_string())
    {
        return invalid(-32600, "Invalid Request");
    }
    if request.get("id").is_none() {
        return StatusCode::ACCEPTED.into_response();
    }
    match tokio::task::spawn_blocking(move || mcp::respond(&request, true)).await {
        Ok(Some(response)) => Json(response).into_response(),
        _ => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::http::HeaderValue;

    fn request(headers: HeaderMap, body: Value) -> StatusCode {
        tokio::runtime::Runtime::new().unwrap().block_on(async {
            handle(State(8765), headers, Bytes::from(body.to_string()))
                .await
                .status()
        })
    }

    #[test]
    fn rejects_foreign_origins_and_rebound_hosts() {
        let mut headers = HeaderMap::new();
        headers.insert("host", HeaderValue::from_static("127.0.0.1:8765"));
        headers.insert("content-type", HeaderValue::from_static("application/json"));
        let notification = json!({"jsonrpc":"2.0","method":"notifications/initialized"});
        assert_eq!(
            request(headers.clone(), notification.clone()),
            StatusCode::ACCEPTED
        );
        headers.insert("origin", HeaderValue::from_static("https://example.org"));
        assert_eq!(
            request(headers.clone(), notification.clone()),
            StatusCode::FORBIDDEN
        );
        headers.remove("origin");
        headers.insert("host", HeaderValue::from_static("example.org:8765"));
        assert_eq!(request(headers, notification), StatusCode::FORBIDDEN);
    }

    #[test]
    fn http_cannot_list_or_invoke_the_stdio_export_tool() {
        let list = json!({"jsonrpc":"2.0","id":1,"method":"tools/list"});
        let names = |local_only| {
            mcp::respond(&list, local_only).unwrap()["result"]["tools"]
                .as_array()
                .unwrap()
                .iter()
                .any(|tool| tool["name"] == "export_course")
        };
        assert!(names(false));
        assert!(!names(true));
        let call = json!({"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"export_course","arguments":{}}});
        let response = mcp::respond(&call, true).unwrap();
        assert_eq!(response["result"]["isError"], true);
        assert_eq!(response["result"]["content"][0]["text"], "Unknown tool");
    }
}

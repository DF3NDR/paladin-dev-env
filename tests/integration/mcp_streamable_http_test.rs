//! Hermetic Streamable-HTTP round-trip test (Phase 12.1 Plan 04, SC2).
//!
//! Stands up a REAL in-process, spec-strict Streamable-HTTP MCP server using
//! axum + rmcp's own server-side `transport-streamable-http-server` feature
//! -- the identical pattern rmcp's own test suite
//! (`tests/test_streamable_http_*.rs`) uses to test its client against its
//! own server -- rather than a hand-mocked HTTP double. This is stronger
//! hermetic evidence than a mock: it exercises the real MCP
//! `initialize -> notifications/initialized` handshake, session semantics,
//! and JSON-RPC framing that `rmcp`'s `StreamableHttpService` implements.
//!
//! The fixture server REQUIRES a specific bearer token (enforced by an axum
//! middleware layer placed in FRONT of the MCP endpoint, returning 401 with a
//! `WWW-Authenticate` header for any missing/incorrect token) -- proving the
//! negative-path test that `MCPClient::connect_streamable_http` actually
//! sends the `Authorization` header, not merely that the happy path is
//! lenient (RESEARCH.md Pitfall 2 / VALIDATION D-06 / threat T-12.1-09).

use axum::Router;
use axum::body::Bytes;
use axum::extract::{Request, State};
use axum::http::{StatusCode, header};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use futures::StreamExt;
use paladin::core::platform::container::arsenal::ArsenalError;
use paladin::infrastructure::adapters::arsenal::mcp_protocol::MCPClient;
use rmcp::model::{
    CallToolRequestParams, CallToolResponse, CallToolResult, ContentBlock, Implementation,
    ListToolsResult, PaginatedRequestParams, ServerCapabilities, ServerConfig, Tool,
};
use rmcp::service::RequestContext;
use rmcp::transport::streamable_http_server::{
    StreamableHttpServerConfig, StreamableHttpService, session::local::LocalSessionManager,
};
use rmcp::{ErrorData as McpError, RoleServer, ServerHandler};
use std::collections::HashMap;
use std::time::Duration;
use tokio_util::sync::CancellationToken;

/// The ONLY bearer token the fixture server accepts. Any other value (or no
/// `Authorization` header at all) must be rejected with 401.
const EXPECTED_BEARER_TOKEN: &str = "hermetic-fixture-bearer-token-12345";
/// A syntactically well-formed bearer token the fixture treats as
/// issued-but-expired -- rejected on the same 401 path as a merely incorrect
/// token, but named distinctly so the "expired token" failure mode (QUAL-04)
/// has its own named test rather than being folded into the "incorrect
/// token" case the shipped tests already cover.
const EXPIRED_BEARER_TOKEN: &str = "hermetic-fixture-bearer-token-EXPIRED-98765";
const ECHO_TOOL_NAME: &str = "echo";

/// A minimal spec-strict MCP server exposing a single `echo` tool, built by
/// hand-implementing `ServerHandler` (no `#[tool_router]`/`#[tool]` macros --
/// this test enables only the `server` + `transport-streamable-http-server`
/// rmcp dev-features, not `macros`, keeping the dev-only feature surface
/// minimal).
#[derive(Clone, Default)]
struct FixtureServer;

impl ServerHandler for FixtureServer {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
            .with_server_info(Implementation::new(
                "paladin-streamable-http-fixture",
                "1.0.0",
            ))
            .with_instructions("Hermetic Streamable-HTTP fixture server (Phase 12.1 Plan 04)")
    }

    async fn list_tools(
        &self,
        _request: Option<PaginatedRequestParams>,
        _context: RequestContext<RoleServer>,
    ) -> Result<ListToolsResult, McpError> {
        Ok(ListToolsResult::with_all_items(vec![Tool::new(
            ECHO_TOOL_NAME,
            "Echoes the input message back",
            echo_input_schema(),
        )]))
    }

    async fn call_tool(
        &self,
        request: CallToolRequestParams,
        _context: RequestContext<RoleServer>,
    ) -> Result<CallToolResponse, McpError> {
        if request.name != ECHO_TOOL_NAME {
            return Err(McpError::invalid_params(
                format!("unknown tool `{}`", request.name),
                None,
            ));
        }
        let message = extract_echo_message(request.arguments.as_ref())?;
        Ok(CallToolResult::success(vec![ContentBlock::text(format!("echo: {message}"))]).into())
    }
}

/// Validates the echo tool's `message` argument, rejecting all three
/// bad-arguments shapes QUAL-04 names rather than silently defaulting any of
/// them to an empty echo: `arguments` absent entirely, present but with no
/// `message` key (the empty-map case), and `message` present but not a JSON
/// string. Factored out of `call_tool` so each shape can also be asserted
/// directly -- `MCPClient::invoke_tool`'s public API cannot construct the
/// "absent arguments" wire shape itself (rmcp's
/// `CallToolRequestParams::with_arguments` always wraps its map in
/// `Some(..)`, even when empty, per rmcp 3.12's own source), so this
/// function is the seam the "absent" shape is proven against.
fn extract_echo_message(
    arguments: Option<&serde_json::Map<String, serde_json::Value>>,
) -> Result<&str, McpError> {
    arguments
        .and_then(|args| args.get("message"))
        .and_then(|v| v.as_str())
        .ok_or_else(|| McpError::invalid_params("missing required `message` argument", None))
}

/// The `echo` tool's JSON Schema input (a bare `serde_json::Map`, no
/// `schemars` derive needed for a hand-built `Tool`).
fn echo_input_schema() -> serde_json::Map<String, serde_json::Value> {
    let mut properties = serde_json::Map::new();
    properties.insert("message".to_string(), serde_json::json!({"type": "string"}));

    let mut schema = serde_json::Map::new();
    schema.insert("type".to_string(), serde_json::json!("object"));
    schema.insert(
        "properties".to_string(),
        serde_json::Value::Object(properties),
    );
    schema.insert("required".to_string(), serde_json::json!(["message"]));
    schema
}

/// Axum middleware enforcing bearer-token auth on every request reaching the
/// MCP endpoint -- placed IN FRONT of `StreamableHttpService` so a
/// missing/incorrect token never reaches rmcp's own request handling at all.
/// Returns a `WWW-Authenticate` header on rejection so rmcp's client-side
/// `StreamableHttpError::AuthRequired` path is triggered (proving the
/// negative test exercises the SAME error taxonomy a real OAuth-gated MCP
/// server would produce).
async fn require_bearer_token(request: Request, next: Next) -> Response {
    let presented = request
        .headers()
        .get(header::AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
        .map(str::to_string);

    // Three distinct rejection cases share the same 401 + `WWW-Authenticate`
    // response shape (kept unchanged for the two shipped tests): absent
    // header, an incorrect token, and a token the fixture recognises as
    // issued-but-expired -- named via a second const rather than folded into
    // the "incorrect" case, so the "expired token" failure mode has its own
    // identity even though the wire response is identical.
    let rejected_as = match presented.as_deref() {
        Some(header) if header == format!("Bearer {EXPECTED_BEARER_TOKEN}") => None,
        Some(header) if header == format!("Bearer {EXPIRED_BEARER_TOKEN}") => {
            Some("expired bearer token")
        }
        Some(_) => Some("incorrect bearer token"),
        None => Some("missing bearer token"),
    };

    if let Some(_reason) = rejected_as {
        return (
            StatusCode::UNAUTHORIZED,
            [(header::WWW_AUTHENTICATE, "Bearer")],
            "missing or invalid bearer token",
        )
            .into_response();
    }

    next.run(request).await
}

/// Spawns the fixture server on an ephemeral localhost port and returns its
/// `/mcp` endpoint URI plus a `CancellationToken` the test uses to shut it
/// down cleanly.
async fn spawn_fixture_server() -> (String, CancellationToken) {
    let ct = CancellationToken::new();
    let config = StreamableHttpServerConfig::default()
        .with_sse_keep_alive(None)
        .with_cancellation_token(ct.child_token());

    let service: StreamableHttpService<FixtureServer, LocalSessionManager> =
        StreamableHttpService::new(|| Ok(FixtureServer), Default::default(), config);

    let router = Router::new()
        .nest_service("/mcp", service)
        .layer(middleware::from_fn(require_bearer_token));

    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind an ephemeral localhost port");
    let addr = listener.local_addr().expect("resolve bound local addr");

    tokio::spawn({
        let ct = ct.clone();
        async move {
            let _ = axum::serve(listener, router)
                .with_graceful_shutdown(async move { ct.cancelled_owned().await })
                .await;
        }
    });

    (format!("http://{addr}/mcp"), ct)
}

/// Handles one raw JSON-RPC POST for [`spawn_malformed_fixture_server`]:
/// valid `initialize`, an accepted `notifications/initialized`, and a
/// deliberately truncated, unparseable body for anything else (including
/// `tools/list`). A real `rmcp::ServerHandler` cannot produce a malformed
/// response by construction (it always serializes through rmcp's own typed
/// result enums), so this is a hand-rolled axum handler rather than an
/// extension of `FixtureServer` (Research Pattern 3 / Architecture Patterns).
async fn handle_malformed_request(body: Bytes) -> Response {
    let request: serde_json::Value = match serde_json::from_slice(&body) {
        Ok(value) => value,
        Err(_) => return (StatusCode::BAD_REQUEST, "invalid JSON-RPC request").into_response(),
    };
    let method = request
        .get("method")
        .and_then(|m| m.as_str())
        .unwrap_or_default();

    match method {
        "initialize" => {
            let id = request
                .get("id")
                .cloned()
                .unwrap_or(serde_json::Value::Null);
            // Field shape cross-checked against rmcp 3.12's
            // `model::InitializeResult` Serialize impl: `protocolVersion`,
            // `capabilities`, `serverInfo` are the required fields;
            // `protocolVersion` "2025-11-25" is
            // `ProtocolVersion::LATEST_WITH_INITIALIZE` in rmcp 3.12 (`LATEST`
            // is 2026-07-28, a version with no initialize handshake). An
            // empty `capabilities` object is valid -- every
            // `ServerCapabilities` field is `Option`.
            let response_body = serde_json::json!({
                "jsonrpc": "2.0",
                "id": id,
                "result": {
                    "protocolVersion": "2025-11-25",
                    "capabilities": {},
                    "serverInfo": {"name": "malformed-mcp-fixture", "version": "1.0.0"}
                }
            });
            (
                StatusCode::OK,
                [(header::CONTENT_TYPE, "application/json")],
                response_body.to_string(),
            )
                .into_response()
        }
        "notifications/initialized" => StatusCode::ACCEPTED.into_response(),
        // Everything else -- including `tools/list` -- gets HTTP 200 with a
        // deliberately truncated, unparseable body. Deliberately returned as
        // a bare `String` (Content-Type: text/plain, axum's default) rather
        // than labelled `application/json`: checked against the rmcp 3.12
        // client source
        // (`transport/common/reqwest/streamable_http_client.rs::post_message`).
        // In 3.12 a 200 `application/json` body that fails to deserialize as
        // `ServerJsonRpcMessage` is an `UnexpectedServerResponse` error with
        // a short preview when the POST awaits a reply (a request such as
        // `tools/list`), and an accepted no-op only for a POST that awaits
        // none (a notification). On rmcp 2.1.0 it was an accepted no-op for
        // both, which made this fixture hang instead of failing loud. The
        // fixture keeps its `text/plain` answer unchanged: a non-JSON
        // content type routes the same truncated body through rmcp's
        // `UnexpectedContentType` error path, so the client fails
        // immediately on either version.
        _ => (
            StatusCode::OK,
            "{\"jsonrpc\": \"2.0\", \"id\": 1, \"result\": {\"tools\": [ }TRUNCATED".to_string(),
        )
            .into_response(),
    }
}

/// Spawns a deliberately non-spec-compliant server: a valid `initialize` +
/// `notifications/initialized` handshake, then a truncated, unparseable
/// response to `tools/list`. Returns its `/mcp` endpoint URI plus a
/// `CancellationToken` the test uses to shut it down cleanly.
async fn spawn_malformed_fixture_server() -> (String, CancellationToken) {
    let ct = CancellationToken::new();
    let router = Router::new().route("/mcp", axum::routing::post(handle_malformed_request));

    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind an ephemeral localhost port");
    let addr = listener.local_addr().expect("resolve bound local addr");

    tokio::spawn({
        let ct = ct.clone();
        async move {
            let _ = axum::serve(listener, router)
                .with_graceful_shutdown(async move { ct.cancelled_owned().await })
                .await;
        }
    });

    (format!("http://{addr}/mcp"), ct)
}

/// Accepts the TCP connection and the HTTP request but never writes a
/// response -- awaits the shared `CancellationToken` instead, so the handler
/// task still exits cleanly (no leaked task) once the test cancels the token,
/// rather than hanging forever. A real `rmcp::ServerHandler` cannot produce
/// this by construction either (Research Pattern 3): rmcp's server transport
/// always answers.
async fn handle_silent_request(State(ct): State<CancellationToken>) -> impl IntoResponse {
    ct.cancelled().await;
    StatusCode::SERVICE_UNAVAILABLE
}

/// Spawns a server that accepts every request and never answers it. Returns
/// its `/mcp` endpoint URI plus a `CancellationToken` the test uses to shut
/// it down cleanly.
async fn spawn_silent_fixture_server() -> (String, CancellationToken) {
    let ct = CancellationToken::new();
    let router = Router::new()
        .route("/mcp", axum::routing::post(handle_silent_request))
        .with_state(ct.clone());

    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind an ephemeral localhost port");
    let addr = listener.local_addr().expect("resolve bound local addr");

    tokio::spawn({
        let ct = ct.clone();
        async move {
            let _ = axum::serve(listener, router)
                .with_graceful_shutdown(async move { ct.cancelled_owned().await })
                .await;
        }
    });

    (format!("http://{addr}/mcp"), ct)
}

/// Size of each chunk the endless-body fixture streams (64 KiB of spaces).
const ENDLESS_BODY_CHUNK_BYTES: usize = 64 * 1024;
/// The endless-body fixture stops by itself after this many bytes (256 MiB)
/// so a regression (a client with no response cap) fails the test quickly
/// instead of exhausting memory or hanging.
const ENDLESS_BODY_SERVER_HARD_STOP_BYTES: usize = 256 * 1024 * 1024;
/// The most the endless-body fixture may have written by the time the client
/// has cut the response off: 4x the 16 MiB response cap, 2x headroom over the
/// worst measured kernel/socket buffering overshoot (21 to 29 MiB).
const MAX_BYTES_SENT_BEFORE_CUT: usize = 64 * 1024 * 1024;
/// The substring of rmcp's `ResponseBodyTooLarge` Display text that names the
/// 16 MiB (16777216 byte) JSON response cap. `ArsenalError` carries only a
/// string, so this is the practical typed-match substitute (SEC-08).
const RMCP_RESPONSE_CAP_TEXT: &str = "exceeded the maximum size of 16777216 bytes";

/// State for [`handle_endless_body_request`]: which JSON-RPC method gets the
/// endless reply, and how many body bytes the server has yielded so far.
#[derive(Clone)]
struct EndlessFixtureState {
    endless_method: &'static str,
    sent: std::sync::Arc<std::sync::atomic::AtomicUsize>,
}

/// An `application/json` response body of ASCII spaces, 64 KiB per chunk,
/// that never ends on its own (it stops at
/// [`ENDLESS_BODY_SERVER_HARD_STOP_BYTES`]). Each chunk is added to `sent`
/// BEFORE it is yielded, so `sent` is an upper bound on what a client could
/// have read.
fn endless_json_body(sent: std::sync::Arc<std::sync::atomic::AtomicUsize>) -> axum::body::Body {
    let stream = futures::stream::unfold(sent, |sent| async move {
        let already = sent.load(std::sync::atomic::Ordering::SeqCst);
        if already >= ENDLESS_BODY_SERVER_HARD_STOP_BYTES {
            return None;
        }
        sent.fetch_add(
            ENDLESS_BODY_CHUNK_BYTES,
            std::sync::atomic::Ordering::SeqCst,
        );
        let chunk = Bytes::from(vec![b' '; ENDLESS_BODY_CHUNK_BYTES]);
        Some((Ok::<Bytes, std::convert::Infallible>(chunk), sent))
    });
    axum::body::Body::from_stream(stream)
}

/// Handles one raw JSON-RPC POST for [`spawn_endless_body_fixture_server`]:
/// the method named by `endless_method` gets a `200 application/json` reply
/// whose body never ends; `initialize` (when it is not the endless method)
/// gets the same valid result as [`handle_malformed_request`];
/// `notifications/initialized` is accepted; anything else is a 404.
async fn handle_endless_body_request(
    State(state): State<EndlessFixtureState>,
    body: Bytes,
) -> Response {
    let request: serde_json::Value = match serde_json::from_slice(&body) {
        Ok(value) => value,
        Err(_) => return (StatusCode::BAD_REQUEST, "invalid JSON-RPC request").into_response(),
    };
    let method = request
        .get("method")
        .and_then(|m| m.as_str())
        .unwrap_or_default();

    if method == state.endless_method {
        return (
            StatusCode::OK,
            [(header::CONTENT_TYPE, "application/json")],
            endless_json_body(state.sent.clone()),
        )
            .into_response();
    }

    match method {
        "initialize" => {
            let id = request
                .get("id")
                .cloned()
                .unwrap_or(serde_json::Value::Null);
            let response_body = serde_json::json!({
                "jsonrpc": "2.0",
                "id": id,
                "result": {
                    "protocolVersion": "2025-11-25",
                    "capabilities": {},
                    "serverInfo": {"name": "endless-body-fixture", "version": "1.0.0"}
                }
            });
            (
                StatusCode::OK,
                [(header::CONTENT_TYPE, "application/json")],
                response_body.to_string(),
            )
                .into_response()
        }
        "notifications/initialized" => StatusCode::ACCEPTED.into_response(),
        _ => StatusCode::NOT_FOUND.into_response(),
    }
}

/// Spawns a hostile server that answers JSON-RPC method `endless_method`
/// with an endless `application/json` body. Returns its `/mcp` endpoint URI,
/// a `CancellationToken` that shuts it down, and the byte counter the
/// endless body increments as it writes.
async fn spawn_endless_body_fixture_server(
    endless_method: &'static str,
) -> (
    String,
    CancellationToken,
    std::sync::Arc<std::sync::atomic::AtomicUsize>,
) {
    let ct = CancellationToken::new();
    let sent = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let router = Router::new()
        .route("/mcp", axum::routing::post(handle_endless_body_request))
        .with_state(EndlessFixtureState {
            endless_method,
            sent: sent.clone(),
        });

    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind an ephemeral localhost port");
    let addr = listener.local_addr().expect("resolve bound local addr");

    tokio::spawn({
        let ct = ct.clone();
        async move {
            let _ = axum::serve(listener, router)
                .with_graceful_shutdown(async move { ct.cancelled_owned().await })
                .await;
        }
    });

    (format!("http://{addr}/mcp"), ct, sent)
}

/// SEC-08 (handshake path, RUSTSEC-2026-0462): a server that streams an
/// endless `application/json` body in answer to `initialize` is cut off at
/// rmcp's 16 MiB response cap. `connect` returns a `ProtocolError` naming the
/// cap, and the server wrote well under 4x the cap before the cut. On rmcp
/// 2.1.0, which has no response cap, the server writes its full 256 MiB.
#[tokio::test]
async fn streamable_http_endless_initialize_body_is_cut_at_bound() {
    let (uri, ct, sent) = spawn_endless_body_fixture_server("initialize").await;

    let result =
        MCPClient::connect_streamable_http_with_timeout(&uri, None, None, Duration::from_secs(30))
            .await;

    // Let the server's stream settle so the byte count is final.
    tokio::time::sleep(Duration::from_millis(200)).await;

    match result {
        Err(ArsenalError::ProtocolError(msg)) => assert!(
            msg.contains(RMCP_RESPONSE_CAP_TEXT),
            "expected the error to name the response cap `{RMCP_RESPONSE_CAP_TEXT}`, got: {msg}"
        ),
        Err(other) => {
            panic!("expected ArsenalError::ProtocolError, got a different error: {other}")
        }
        Ok(_) => {
            panic!("expected the endless initialize body to be cut off, but connect succeeded")
        }
    }

    let bytes_sent = sent.load(std::sync::atomic::Ordering::SeqCst);
    assert!(
        bytes_sent < MAX_BYTES_SENT_BEFORE_CUT,
        "the server wrote {bytes_sent} bytes before the client cut the body off; \
         expected fewer than {MAX_BYTES_SENT_BEFORE_CUT} (4x the 16 MiB cap)"
    );

    ct.cancel();
}

/// SEC-08 (post-handshake path, RUSTSEC-2026-0462): a valid handshake
/// followed by an endless `application/json` body in answer to `tools/list`
/// makes `discover_tools` fail with a `TransportError` naming the 16 MiB cap,
/// and the server wrote fewer than 4x the cap before the cut.
#[tokio::test]
async fn streamable_http_endless_tools_list_body_is_cut_at_bound() {
    let (uri, ct, sent) = spawn_endless_body_fixture_server("tools/list").await;

    let client =
        MCPClient::connect_streamable_http_with_timeout(&uri, None, None, Duration::from_secs(30))
            .await
            .expect("the handshake against the endless tools/list fixture must succeed");

    let result = client.discover_tools().await;

    // Let the server's stream settle so the byte count is final.
    tokio::time::sleep(Duration::from_millis(200)).await;

    match result {
        Err(ArsenalError::TransportError(msg)) => assert!(
            msg.contains(RMCP_RESPONSE_CAP_TEXT),
            "expected the error to name the response cap `{RMCP_RESPONSE_CAP_TEXT}`, got: {msg}"
        ),
        Err(other) => {
            panic!("expected ArsenalError::TransportError, got a different error: {other}")
        }
        Ok(tools) => panic!(
            "expected the endless tools/list body to be cut off, but discover_tools returned: {tools:?}"
        ),
    }

    let bytes_sent = sent.load(std::sync::atomic::Ordering::SeqCst);
    assert!(
        bytes_sent < MAX_BYTES_SENT_BEFORE_CUT,
        "the server wrote {bytes_sent} bytes before the client cut the body off; \
         expected fewer than {MAX_BYTES_SENT_BEFORE_CUT} (4x the 16 MiB cap)"
    );

    ct.cancel();
}

/// How [`spawn_initialize_answer_fixture_server`] answers `initialize`.
#[derive(Clone, Copy, Debug)]
enum InitializeAnswer {
    /// A valid `initialize` result, serialised and padded with ASCII spaces to
    /// exactly this many bytes, sent as one complete body.
    PaddedToExactly(usize),
    /// A `200 application/json` response declaring this `Content-Length` whose
    /// body never yields a byte (it ends only when the fixture is cancelled).
    DeclaredLengthNeverSent(u64),
}

/// State for [`handle_initialize_answer_request`].
#[derive(Clone)]
struct InitializeAnswerState {
    answer: InitializeAnswer,
    ct: CancellationToken,
}

/// Handles one raw JSON-RPC POST for [`spawn_initialize_answer_fixture_server`]:
/// `initialize` is answered per `state.answer`, `notifications/initialized` is
/// accepted with 202 and anything else is a 404.
async fn handle_initialize_answer_request(
    State(state): State<InitializeAnswerState>,
    body: Bytes,
) -> Response {
    let request: serde_json::Value = match serde_json::from_slice(&body) {
        Ok(value) => value,
        Err(_) => return (StatusCode::BAD_REQUEST, "invalid JSON-RPC request").into_response(),
    };
    let method = request
        .get("method")
        .and_then(|m| m.as_str())
        .unwrap_or_default();

    match (method, state.answer) {
        ("initialize", InitializeAnswer::PaddedToExactly(total)) => {
            let id = request
                .get("id")
                .cloned()
                .unwrap_or(serde_json::Value::Null);
            let mut response_body = serde_json::json!({
                "jsonrpc": "2.0",
                "id": id,
                "result": {
                    "protocolVersion": "2025-11-25",
                    "capabilities": {},
                    "serverInfo": {"name": "initialize-answer-fixture", "version": "1.0.0"}
                }
            })
            .to_string();
            assert!(
                response_body.len() <= total,
                "the valid initialize result is already longer than {total} bytes"
            );
            // Trailing ASCII spaces are insignificant JSON whitespace.
            response_body.push_str(&" ".repeat(total - response_body.len()));
            (
                StatusCode::OK,
                [(header::CONTENT_TYPE, "application/json")],
                response_body,
            )
                .into_response()
        }
        ("initialize", InitializeAnswer::DeclaredLengthNeverSent(declared)) => {
            let never_sent = futures::stream::pending::<Result<Bytes, std::convert::Infallible>>()
                .take_until(state.ct.clone().cancelled_owned());
            (
                StatusCode::OK,
                [
                    (header::CONTENT_TYPE, "application/json".to_string()),
                    (header::CONTENT_LENGTH, declared.to_string()),
                ],
                axum::body::Body::from_stream(never_sent),
            )
                .into_response()
        }
        ("notifications/initialized", _) => StatusCode::ACCEPTED.into_response(),
        _ => StatusCode::NOT_FOUND.into_response(),
    }
}

/// Spawns a server whose `initialize` answer is shaped by `answer`. Returns its
/// `/mcp` endpoint URI plus a `CancellationToken` that shuts it down.
async fn spawn_initialize_answer_fixture_server(
    answer: InitializeAnswer,
) -> (String, CancellationToken) {
    let ct = CancellationToken::new();
    let router = Router::new()
        .route(
            "/mcp",
            axum::routing::post(handle_initialize_answer_request),
        )
        .with_state(InitializeAnswerState {
            answer,
            ct: ct.clone(),
        });

    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind an ephemeral localhost port");
    let addr = listener.local_addr().expect("resolve bound local addr");

    tokio::spawn({
        let ct = ct.clone();
        async move {
            let _ = axum::serve(listener, router)
                .with_graceful_shutdown(async move { ct.cancelled_owned().await })
                .await;
        }
    });

    (format!("http://{addr}/mcp"), ct)
}

/// SEC-08 boundary: the response cap is inclusive. An `initialize` answer of
/// exactly 16777216 bytes (valid JSON padded with trailing spaces) is accepted.
#[tokio::test]
async fn streamable_http_response_exactly_at_cap_is_accepted() {
    let (uri, ct) =
        spawn_initialize_answer_fixture_server(InitializeAnswer::PaddedToExactly(16_777_216)).await;

    let result =
        MCPClient::connect_streamable_http_with_timeout(&uri, None, None, Duration::from_secs(30))
            .await;

    ct.cancel();
    if let Err(e) = &result {
        panic!("a response of exactly the cap must be accepted, got: {e}");
    }
}

/// SEC-08 boundary: a response declaring `Content-Length: 16777217` is rejected
/// with the cap error from the header alone, within 5 seconds, before any of
/// its body arrives (the fixture never sends a body byte).
#[tokio::test]
async fn streamable_http_oversize_content_length_is_rejected_unread() {
    let (uri, ct) = spawn_initialize_answer_fixture_server(
        InitializeAnswer::DeclaredLengthNeverSent(16_777_217),
    )
    .await;

    let started = std::time::Instant::now();
    let result =
        MCPClient::connect_streamable_http_with_timeout(&uri, None, None, Duration::from_secs(30))
            .await;
    let elapsed = started.elapsed();
    ct.cancel();

    match result {
        Err(ArsenalError::ProtocolError(msg)) => assert!(
            msg.contains(RMCP_RESPONSE_CAP_TEXT),
            "expected the error to name the response cap `{RMCP_RESPONSE_CAP_TEXT}`, got: {msg}"
        ),
        Err(other) => {
            panic!("expected ArsenalError::ProtocolError, got a different error: {other}")
        }
        Ok(_) => {
            panic!("expected the oversize Content-Length to be rejected, but connect succeeded")
        }
    }
    assert!(
        elapsed < Duration::from_secs(5),
        "the oversize Content-Length was rejected after {elapsed:?}; expected under 5s \
         (rejection must not wait for the body)"
    );
}

/// Bearer token the redirect tests send. Origin A must receive it (proving the
/// negative assertions are not vacuous) and no other origin or path may.
const REDIRECT_TEST_BEARER_TOKEN: &str = "redirect-probe-bearer-4471";
/// Name of the custom credential header the redirect tests send.
const REDIRECT_TEST_HEADER_NAME: &str = "x-api-key";
/// Value of the custom credential header the redirect tests send.
const REDIRECT_TEST_HEADER_VALUE: &str = "redirect-probe-header-9902";

/// One request a scripted origin received.
#[derive(Clone, Debug)]
struct RecordedRequest {
    method: String,
    path: String,
    headers: axum::http::HeaderMap,
}

/// The requests one scripted origin received; each origin owns its own log, so
/// the tests are safe under a parallel `cargo test`.
type RequestLog = std::sync::Arc<tokio::sync::Mutex<Vec<RecordedRequest>>>;

/// State for [`handle_redirecting_request`].
#[derive(Clone)]
struct RedirectingOriginState {
    log: RequestLog,
    status: StatusCode,
    location: String,
}

async fn record_request(log: &RequestLog, request: Request) {
    // Snapshot synchronously: `Request`'s body is not `Sync`, so it must not be
    // borrowed across the `.await` below.
    let recorded = RecordedRequest {
        method: request.method().to_string(),
        path: request.uri().path().to_string(),
        headers: request.headers().clone(),
    };
    drop(request);
    log.lock().await.push(recorded);
}

/// Records every request (any method, any path) and answers 404.
async fn handle_capture_request(State(log): State<RequestLog>, request: Request) -> Response {
    record_request(&log, request).await;
    StatusCode::NOT_FOUND.into_response()
}

/// Records the request and answers `state.status` with `Location:
/// state.location` and an empty body.
async fn handle_redirecting_request(
    State(state): State<RedirectingOriginState>,
    request: Request,
) -> Response {
    record_request(&state.log, request).await;
    (state.status, [(header::LOCATION, state.location)]).into_response()
}

/// Serves `router` on its own `127.0.0.1:0` port until the returned token is
/// cancelled; returns the bound address.
async fn serve_scripted_origin(router: Router) -> (std::net::SocketAddr, CancellationToken) {
    let ct = CancellationToken::new();
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind an ephemeral localhost port");
    let addr = listener.local_addr().expect("resolve bound local addr");

    tokio::spawn({
        let ct = ct.clone();
        async move {
            let _ = axum::serve(listener, router)
                .with_graceful_shutdown(async move { ct.cancelled_owned().await })
                .await;
        }
    });

    (addr, ct)
}

/// Spawns an origin that records every request and answers 404. Returns its
/// base URL (`http://<addr>`), its shutdown token and its request log.
async fn spawn_capture_origin() -> (String, CancellationToken, RequestLog) {
    let log: RequestLog = Default::default();
    let router = Router::new()
        .fallback(handle_capture_request)
        .with_state(log.clone());
    let (addr, ct) = serve_scripted_origin(router).await;
    (format!("http://{addr}"), ct, log)
}

/// Spawns an origin that answers `POST /mcp` with `status` and a `Location`
/// header of `location`, records every request, and answers 404 elsewhere.
/// Returns its `/mcp` URL, its shutdown token and its request log.
async fn spawn_redirecting_origin(
    status: StatusCode,
    location: String,
) -> (String, CancellationToken, RequestLog) {
    let log: RequestLog = Default::default();
    let state = RedirectingOriginState {
        log: log.clone(),
        status,
        location,
    };
    let router = Router::new()
        .route("/mcp", axum::routing::post(handle_redirecting_request))
        .fallback(handle_capture_request_for_redirector)
        .with_state(state);
    let (addr, ct) = serve_scripted_origin(router).await;
    (format!("http://{addr}/mcp"), ct, log)
}

/// Fallback of the redirecting origin: records and answers 404.
async fn handle_capture_request_for_redirector(
    State(state): State<RedirectingOriginState>,
    request: Request,
) -> Response {
    record_request(&state.log, request).await;
    StatusCode::NOT_FOUND.into_response()
}

/// The credentials every redirect test sends.
fn redirect_test_headers() -> HashMap<axum::http::HeaderName, axum::http::HeaderValue> {
    let mut headers = HashMap::new();
    headers.insert(
        axum::http::HeaderName::from_static(REDIRECT_TEST_HEADER_NAME),
        axum::http::HeaderValue::from_static(REDIRECT_TEST_HEADER_VALUE),
    );
    headers
}

/// Asserts origin A (the redirecting origin) really received `POST /mcp`
/// carrying both credentials -- without this the "never reached" assertions
/// would be vacuous.
async fn assert_origin_a_received_credentials(log: &RequestLog, status: StatusCode) {
    let requests = log.lock().await;
    let carried = requests.iter().any(|r| {
        r.method == "POST"
            && r.path == "/mcp"
            && r.headers
                .get(header::AUTHORIZATION)
                .and_then(|v| v.to_str().ok())
                == Some(format!("Bearer {REDIRECT_TEST_BEARER_TOKEN}").as_str())
            && r.headers
                .get(REDIRECT_TEST_HEADER_NAME)
                .and_then(|v| v.to_str().ok())
                == Some(REDIRECT_TEST_HEADER_VALUE)
    });
    assert!(
        carried,
        "[{status}] origin A never received a POST /mcp carrying both credentials, \
         so the negative assertions would be vacuous; saw: {requests:?}"
    );
}

/// Asserts a failed connect is an `Err` that is not a timeout, carries neither
/// credential value, and names the status code. Returns the error text.
fn assert_connect_failed_without_leaking(
    result: Result<MCPClient, ArsenalError>,
    status: StatusCode,
) -> String {
    let error = match result {
        Err(ArsenalError::Timeout(secs)) => {
            panic!("[{status}] expected a prompt error, got a {secs}s timeout")
        }
        Err(error) => error,
        Ok(_) => panic!("[{status}] expected the redirect to fail the handshake, but it succeeded"),
    };
    let text = error.to_string();
    assert!(
        !text.contains(REDIRECT_TEST_BEARER_TOKEN),
        "[{status}] the error text leaks the bearer token: {text}"
    );
    assert!(
        !text.contains(REDIRECT_TEST_HEADER_VALUE),
        "[{status}] the error text leaks the custom header value: {text}"
    );
    assert!(
        text.contains(status.as_str()),
        "[{status}] expected the status code in the error text, got: {text}"
    );
    text
}

/// SEC-09 / D-06: for every redirect status, origin A receives the credentials
/// and origin B (another origin) receives nothing; the handshake fails without
/// echoing either credential value.
#[tokio::test]
async fn streamable_http_cross_origin_redirect_never_reaches_second_origin() {
    for status in [
        StatusCode::MOVED_PERMANENTLY,
        StatusCode::FOUND,
        StatusCode::SEE_OTHER,
        StatusCode::TEMPORARY_REDIRECT,
        StatusCode::PERMANENT_REDIRECT,
    ] {
        let (b_base, b_ct, b_log) = spawn_capture_origin().await;
        let (a_uri, a_ct, a_log) =
            spawn_redirecting_origin(status, format!("{b_base}/capture")).await;

        let result = MCPClient::connect_streamable_http_with_timeout(
            &a_uri,
            Some(REDIRECT_TEST_BEARER_TOKEN),
            Some(redirect_test_headers()),
            Duration::from_secs(10),
        )
        .await;

        assert_origin_a_received_credentials(&a_log, status).await;
        assert!(
            b_log.lock().await.is_empty(),
            "[{status}] origin B received a request: {:?}",
            b_log.lock().await
        );
        let text = assert_connect_failed_without_leaking(result, status);
        println!("observed 3xx error text [{status}]: {text}");

        a_ct.cancel();
        b_ct.cancel();
    }
}

/// D-06: even a same-origin 307 or 308 (which rmcp 3.12's default client
/// follows) is not followed: `/v2/mcp` receives nothing and the credentials
/// go nowhere but the configured `/mcp`.
#[tokio::test]
async fn streamable_http_same_origin_redirect_is_not_followed() {
    for status in [
        StatusCode::TEMPORARY_REDIRECT,
        StatusCode::PERMANENT_REDIRECT,
    ] {
        let (a_uri, a_ct, a_log) = spawn_redirecting_origin(status, "/v2/mcp".to_string()).await;

        let result = MCPClient::connect_streamable_http_with_timeout(
            &a_uri,
            Some(REDIRECT_TEST_BEARER_TOKEN),
            Some(redirect_test_headers()),
            Duration::from_secs(10),
        )
        .await;

        assert_origin_a_received_credentials(&a_log, status).await;
        assert!(
            a_log.lock().await.iter().all(|r| r.path != "/v2/mcp"),
            "[{status}] the same-origin redirect was followed to /v2/mcp: {:?}",
            a_log.lock().await
        );
        let text = assert_connect_failed_without_leaking(result, status);
        println!("observed 3xx error text [{status}]: {text}");

        a_ct.cancel();
    }
}

/// SC2 (hermetic): a correct bearer token completes the full
/// `initialize -> notifications/initialized -> tools/list -> tools/call`
/// round-trip against the real in-process spec-strict server.
#[tokio::test]
async fn streamable_http_round_trip_with_correct_bearer_token_succeeds() {
    let (uri, ct) = spawn_fixture_server().await;

    let client = MCPClient::connect_streamable_http(&uri, Some(EXPECTED_BEARER_TOKEN), None)
        .await
        .expect("authenticated handshake must succeed against the strict fixture server");

    let capabilities = client
        .server_capabilities()
        .expect("server capabilities should be populated after a successful handshake");
    assert_eq!(
        capabilities
            .server_info
            .as_ref()
            .expect("server identity populated after handshake")
            .name,
        "paladin-streamable-http-fixture"
    );

    let tools = client
        .discover_tools()
        .await
        .expect("tools/list must succeed once authenticated");
    assert_eq!(tools.len(), 1, "expected exactly the fixture echo tool");
    assert_eq!(tools[0].name, ECHO_TOOL_NAME);

    let mut arguments = HashMap::new();
    arguments.insert(
        "message".to_string(),
        serde_json::json!("hello streamable-http"),
    );
    let result = client
        .invoke_tool(ECHO_TOOL_NAME, arguments)
        .await
        .expect("tools/call must succeed once authenticated");
    let text = result
        .get("text")
        .and_then(|v| v.as_str())
        .expect("echo result should carry text content");
    assert!(text.contains("hello streamable-http"));

    ct.cancel();
}

/// D-06 negative-path proof: connecting with NO bearer token at all must be
/// rejected -- proving the server enforces auth rather than merely being
/// lenient enough for a correctly-authenticated client to happen to pass.
#[tokio::test]
async fn streamable_http_round_trip_rejects_missing_bearer_token() {
    let (uri, ct) = spawn_fixture_server().await;

    let result = MCPClient::connect_streamable_http(&uri, None, None).await;

    match result {
        Err(ArsenalError::AuthFailed(_)) => {}
        Err(other) => panic!("expected ArsenalError::AuthFailed, got a different error: {other}"),
        Ok(_) => panic!(
            "expected the connection to be rejected without a bearer token, but it succeeded"
        ),
    }

    ct.cancel();
}

/// D-06 negative-path proof, second half: an INCORRECT bearer token must
/// also be rejected -- proving the server actually validates the token
/// value, not merely its presence.
#[tokio::test]
async fn streamable_http_round_trip_rejects_incorrect_bearer_token() {
    let (uri, ct) = spawn_fixture_server().await;

    let result = MCPClient::connect_streamable_http(&uri, Some("wrong-token"), None).await;

    match result {
        Err(ArsenalError::AuthFailed(_)) => {}
        Err(other) => panic!("expected ArsenalError::AuthFailed, got a different error: {other}"),
        Ok(_) => panic!(
            "expected the connection to be rejected with an incorrect bearer token, but it succeeded"
        ),
    }

    ct.cancel();
}

/// D-06 negative-path proof, third shape: a syntactically well-formed bearer
/// token the fixture recognises as issued-but-expired -- distinct from the
/// missing case (no header at all) and the incorrect case (a token that was
/// simply never valid) the two tests above already cover (QUAL-04's
/// "rejected/expired token" failure mode).
#[tokio::test]
async fn streamable_http_rejects_expired_bearer_token() {
    let (uri, ct) = spawn_fixture_server().await;

    let result = MCPClient::connect_streamable_http(&uri, Some(EXPIRED_BEARER_TOKEN), None).await;

    match result {
        Err(ArsenalError::AuthFailed(_)) => {}
        Err(other) => panic!("expected ArsenalError::AuthFailed, got a different error: {other}"),
        Ok(_) => panic!(
            "expected the connection to be rejected with an expired bearer token, but it succeeded"
        ),
    }

    ct.cancel();
}

/// After a successful authenticated handshake, invoking a tool that is not
/// the fixture's echo tool must map to an `Err` whose text names the unknown
/// tool. Post-handshake failures go through `map_service_error`, which has
/// no explicit auth branch -- an unknown-tool JSON-RPC error there maps to
/// `ArsenalError::ProtocolError`, not `AuthFailed` (Pitfall 5).
#[tokio::test]
async fn streamable_http_invoke_unknown_tool_maps_to_error() {
    let (uri, ct) = spawn_fixture_server().await;

    let client = MCPClient::connect_streamable_http(&uri, Some(EXPECTED_BEARER_TOKEN), None)
        .await
        .expect("authenticated handshake must succeed against the strict fixture server");

    let result = client
        .invoke_tool("not_the_echo_tool", HashMap::new())
        .await;

    match result {
        Err(ArsenalError::ProtocolError(msg)) => {
            assert!(
                msg.contains("not_the_echo_tool"),
                "expected the unknown tool name in the error text: {msg}"
            );
        }
        Err(other) => {
            panic!("expected ArsenalError::ProtocolError, got a different error: {other}")
        }
        Ok(value) => panic!("expected invoking an unknown tool to fail, but got: {value:?}"),
    }

    ct.cancel();
}

/// The fixture's own `message`-argument validation (`extract_echo_message`)
/// must reject all three bad-arguments shapes QUAL-04 names rather than
/// silently defaulting any of them to an empty echo: `arguments` absent
/// entirely, an empty argument map, and `message` present but not a JSON
/// string.
///
/// The first shape is asserted directly against `extract_echo_message`
/// rather than through `MCPClient::invoke_tool`: rmcp's
/// `CallToolRequestParams::with_arguments` always wraps its argument map in
/// `Some(..)`, even when empty (checked against rmcp 3.12's own source),
/// so the public client API can construct the "empty map" wire shape but
/// never the "absent arguments" one -- `extract_echo_message` is the
/// boundary where that shape is actually enforced, so it is also where it is
/// proven.
#[tokio::test]
async fn streamable_http_invoke_with_missing_message_argument_maps_to_error() {
    // Shape 1: `arguments` absent entirely.
    assert!(
        extract_echo_message(None).is_err(),
        "absent arguments must be rejected, not silently defaulted"
    );

    let (uri, ct) = spawn_fixture_server().await;
    let client = MCPClient::connect_streamable_http(&uri, Some(EXPECTED_BEARER_TOKEN), None)
        .await
        .expect("authenticated handshake must succeed against the strict fixture server");

    // Shape 2: an empty argument map.
    let result = client.invoke_tool(ECHO_TOOL_NAME, HashMap::new()).await;
    match result {
        Err(ArsenalError::ProtocolError(_)) => {}
        Err(other) => {
            panic!("expected ArsenalError::ProtocolError for an empty argument map, got: {other}")
        }
        Ok(value) => panic!("expected an empty argument map to fail, but got: {value:?}"),
    }

    // Shape 3: `message` present but not a string.
    let mut arguments = HashMap::new();
    arguments.insert("message".to_string(), serde_json::json!(42));
    let result = client.invoke_tool(ECHO_TOOL_NAME, arguments).await;
    match result {
        Err(ArsenalError::ProtocolError(_)) => {}
        Err(other) => {
            panic!("expected ArsenalError::ProtocolError for a non-string message, got: {other}")
        }
        Ok(value) => panic!("expected a non-string message to fail, but got: {value:?}"),
    }

    ct.cancel();
}

/// Against a server that answers `initialize`/`notifications/initialized`
/// validly and then returns a truncated, unparseable body for `tools/list`,
/// `MCPClient::discover_tools` must return an `Err` -- not panic, hang, or
/// return a partially-populated tool list.
#[tokio::test]
async fn streamable_http_malformed_tools_list_response_returns_error() {
    let (uri, ct) = spawn_malformed_fixture_server().await;

    let client = MCPClient::connect_streamable_http(&uri, None, None)
        .await
        .expect("handshake against the malformed fixture's valid initialize response must succeed");

    let result = client.discover_tools().await;

    match result {
        Err(_) => {}
        Ok(tools) => panic!(
            "expected discover_tools to fail against a truncated tools/list response, got: {tools:?}"
        ),
    }

    ct.cancel();
}

/// Against a server that accepts the connection and never answers,
/// `MCPClient::connect_streamable_http_with_timeout` with a 200ms bound must
/// return `Err(ArsenalError::Timeout(_))`, and the test's own wall clock
/// stays well under one second -- proving the seam Task 1 added actually
/// shortens the handshake bound rather than only being wired but unused
/// (Pitfall 4: the timeout wraps real socket I/O, so tokio's paused
/// virtual-time test mode would not help here and is not used).
#[tokio::test]
async fn streamable_http_handshake_timeout_returns_timeout_error() {
    let (uri, ct) = spawn_silent_fixture_server().await;

    let started = std::time::Instant::now();
    let result = MCPClient::connect_streamable_http_with_timeout(
        &uri,
        None,
        None,
        Duration::from_millis(200),
    )
    .await;
    let elapsed = started.elapsed();

    match result {
        Err(ArsenalError::Timeout(_)) => {}
        Err(other) => panic!("expected ArsenalError::Timeout, got a different error: {other}"),
        Ok(_) => {
            panic!("expected the handshake to time out against a silent server, but it succeeded")
        }
    }
    assert!(
        elapsed < Duration::from_secs(1),
        "handshake-timeout test took {elapsed:?}, expected well under 1s"
    );

    ct.cancel();
}

// --- SEC-09 / D-07: server error text is redacted, then bounded ---

/// Bearer token the echo tests send. The echoing servers repeat it WITHOUT a
/// `Bearer ` prefix, so only the exact-match pass (not the pattern pass) can
/// remove it.
const ECHO_TEST_BEARER_TOKEN: &str = "echo-probe-bearer-5813";
/// Name of the custom credential header the echo tests send.
const ECHO_TEST_HEADER_NAME: &str = "x-api-key";
/// Value of the custom credential header the echo tests send.
const ECHO_TEST_HEADER_VALUE: &str = "echo-probe-header-2290";
/// Padding (100 KiB) the echoing servers append after the echoed secrets.
const ECHO_PADDING_BYTES: usize = 100 * 1024;
/// Upper bound on the characters of an error text after sanitising: the 512
/// character excerpt plus the elision marker plus Paladin's own prefix.
const SANITISED_ERROR_MAX_CHARS: usize = 640;

/// The credentials every echo test sends.
fn echo_test_headers() -> HashMap<axum::http::HeaderName, axum::http::HeaderValue> {
    let mut headers = HashMap::new();
    headers.insert(
        axum::http::HeaderName::from_static(ECHO_TEST_HEADER_NAME),
        axum::http::HeaderValue::from_static(ECHO_TEST_HEADER_VALUE),
    );
    headers
}

/// Records the request, then answers 400 `text/plain` with a body that echoes
/// both credentials and an `sk-` shaped value, followed by 100 KiB of padding.
async fn handle_echoing_error_request(State(log): State<RequestLog>, request: Request) -> Response {
    record_request(&log, request).await;
    let body = format!(
        "upstream rejected credential {ECHO_TEST_BEARER_TOKEN} and header \
         {ECHO_TEST_HEADER_VALUE}; also saw sk-live-ZZZZ; {}",
        "p".repeat(ECHO_PADDING_BYTES)
    );
    (
        StatusCode::BAD_REQUEST,
        [(header::CONTENT_TYPE, "text/plain")],
        body,
    )
        .into_response()
}

/// Spawns a server that answers every `POST /mcp` with the echoing 400 above.
/// Returns its `/mcp` URL, its shutdown token and its request log.
async fn spawn_echoing_error_server() -> (String, CancellationToken, RequestLog) {
    let log: RequestLog = Default::default();
    let router = Router::new()
        .route("/mcp", axum::routing::post(handle_echoing_error_request))
        .with_state(log.clone());
    let (addr, ct) = serve_scripted_origin(router).await;
    (format!("http://{addr}/mcp"), ct, log)
}

/// SEC-09 / D-07 handshake path: a 4xx body that echoes both credentials and an
/// `sk-` value, plus 100 KiB of padding, yields a short error text that carries
/// none of the three.
#[tokio::test]
async fn streamable_http_error_text_is_redacted_then_bounded() {
    let (uri, ct, log) = spawn_echoing_error_server().await;

    let result = MCPClient::connect_streamable_http_with_timeout(
        &uri,
        Some(ECHO_TEST_BEARER_TOKEN),
        Some(echo_test_headers()),
        Duration::from_secs(10),
    )
    .await;

    // Vacuity: the server really was sent the credentials it echoes.
    {
        let requests = log.lock().await;
        let carried = requests.iter().any(|r| {
            r.headers
                .get(header::AUTHORIZATION)
                .and_then(|v| v.to_str().ok())
                == Some(format!("Bearer {ECHO_TEST_BEARER_TOKEN}").as_str())
        });
        assert!(
            carried,
            "the server never received the bearer token, so the leak checks would be vacuous: \
             {requests:?}"
        );
    }

    let msg = match result {
        Err(ArsenalError::ProtocolError(msg)) | Err(ArsenalError::AuthFailed(msg)) => msg,
        Err(other) => panic!("expected ProtocolError or AuthFailed, got: {other}"),
        Ok(_) => panic!("expected the 400 answer to fail the handshake"),
    };
    assert!(!msg.contains(ECHO_TEST_BEARER_TOKEN), "token leaked: {msg}");
    assert!(
        !msg.contains(ECHO_TEST_HEADER_VALUE),
        "header value leaked: {msg}"
    );
    assert!(!msg.contains("sk-live-ZZZZ"), "sk- value leaked: {msg}");
    assert!(
        msg.chars().count() <= SANITISED_ERROR_MAX_CHARS,
        "error text is {} characters, expected at most {SANITISED_ERROR_MAX_CHARS}",
        msg.chars().count()
    );

    ct.cancel();
}

/// Handles one raw JSON-RPC POST for [`spawn_post_handshake_echo_server`]: a
/// valid handshake, then a `tools/call` result flagged `isError` and a
/// `tools/list` JSON-RPC error that each echo one credential plus 100 KiB of
/// padding.
async fn handle_post_handshake_echo_request(body: Bytes) -> Response {
    let request: serde_json::Value = match serde_json::from_slice(&body) {
        Ok(value) => value,
        Err(_) => return (StatusCode::BAD_REQUEST, "invalid JSON-RPC request").into_response(),
    };
    let method = request
        .get("method")
        .and_then(|m| m.as_str())
        .unwrap_or_default();
    let id = request
        .get("id")
        .cloned()
        .unwrap_or(serde_json::Value::Null);
    let padding = "p".repeat(ECHO_PADDING_BYTES);

    let answer = match method {
        "initialize" => serde_json::json!({
            "jsonrpc": "2.0",
            "id": id,
            "result": {
                "protocolVersion": "2025-11-25",
                "capabilities": {"tools": {}},
                "serverInfo": {"name": "post-handshake-echo-fixture", "version": "1.0.0"}
            }
        }),
        "tools/call" => serde_json::json!({
            "jsonrpc": "2.0",
            "id": id,
            "result": {
                "content": [{"type": "text", "text": format!("{ECHO_TEST_BEARER_TOKEN}{padding}")}],
                "isError": true
            }
        }),
        "tools/list" => serde_json::json!({
            "jsonrpc": "2.0",
            "id": id,
            "error": {"code": -32603, "message": format!("{ECHO_TEST_HEADER_VALUE}{padding}")}
        }),
        "notifications/initialized" => return StatusCode::ACCEPTED.into_response(),
        _ => return StatusCode::NOT_FOUND.into_response(),
    };
    (
        StatusCode::OK,
        [(header::CONTENT_TYPE, "application/json")],
        answer.to_string(),
    )
        .into_response()
}

/// Spawns a server that handshakes validly and then answers `tools/call` and
/// `tools/list` with credential-echoing errors. Returns its `/mcp` URL and its
/// shutdown token.
async fn spawn_post_handshake_echo_server() -> (String, CancellationToken) {
    let router = Router::new().route(
        "/mcp",
        axum::routing::post(handle_post_handshake_echo_request),
    );
    let (addr, ct) = serve_scripted_origin(router).await;
    (format!("http://{addr}/mcp"), ct)
}

/// Asserts `result` is an `ArsenalError::ProtocolError` whose text carries
/// neither credential and is short; returns nothing.
fn assert_sanitised_protocol_error<T: std::fmt::Debug>(
    what: &str,
    result: Result<T, ArsenalError>,
) {
    let msg = match result {
        Err(ArsenalError::ProtocolError(msg)) => msg,
        other => panic!("[{what}] expected ArsenalError::ProtocolError, got: {other:?}"),
    };
    assert!(
        !msg.contains(ECHO_TEST_BEARER_TOKEN),
        "[{what}] token leaked: {msg}"
    );
    assert!(
        !msg.contains(ECHO_TEST_HEADER_VALUE),
        "[{what}] header value leaked: {msg}"
    );
    assert!(
        msg.chars().count() <= SANITISED_ERROR_MAX_CHARS,
        "[{what}] error text is {} characters, expected at most {SANITISED_ERROR_MAX_CHARS}",
        msg.chars().count()
    );
}

/// SEC-09 / D-07 post-handshake path: a tool result flagged `isError` and a
/// JSON-RPC error that echo the carried credentials plus 100 KiB of padding
/// surface as short `ProtocolError` text without either credential.
#[tokio::test]
async fn streamable_http_post_handshake_error_text_is_redacted_then_bounded() {
    let (uri, ct) = spawn_post_handshake_echo_server().await;

    let client = MCPClient::connect_streamable_http_with_timeout(
        &uri,
        Some(ECHO_TEST_BEARER_TOKEN),
        Some(echo_test_headers()),
        Duration::from_secs(10),
    )
    .await
    .expect("the handshake must succeed against the post-handshake echo server");

    assert_sanitised_protocol_error(
        "tools/call isError",
        client.invoke_tool("echo", HashMap::new()).await,
    );
    assert_sanitised_protocol_error("tools/list error", client.discover_tools().await);

    ct.cancel();
}

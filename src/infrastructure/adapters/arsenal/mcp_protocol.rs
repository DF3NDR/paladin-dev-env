//! Model Context Protocol (MCP) client facade over the official `rmcp` SDK.
//!
//! # Engine Swap (Phase 12.1 D-01/D-04)
//!
//! This module used to hand-roll the MCP JSON-RPC 2.0 wire protocol
//! (`MCPMessage`/`MCPRequest`/`MCPResponse`/`MCPNotification`/`MCPCapabilities`
//! /`ServerInfo`/`ToolInfo`/`MCPTransport`) and never performed the spec
//! `initialize -> notifications/initialized` handshake before issuing
//! `tools/list`/`tools/call` requests — the #1 correctness gap that blocked
//! spec-strict or hosted MCP servers.
//!
//! `MCPClient` is now a thin facade over `rmcp::service::RunningService`.
//! `rmcp::ServiceExt::serve()` performs the ENTIRE MCP handshake internally
//! for every transport it supports — the hand-rolled engine and the
//! `MCPTransport` trait are retired entirely (superseded by `rmcp::model::*`
//! and rmcp's own transport abstraction).
//!
//! # Example
//!
//! ```no_run
//! use paladin::infrastructure::adapters::arsenal::mcp_protocol::MCPClient;
//!
//! # async fn example() -> Result<(), Box<dyn std::error::Error>> {
//! let client = MCPClient::connect_stdio("python3", &["server.py".to_string()]).await?;
//! let tools = client.discover_tools().await?;
//! println!("Available tools: {:?}", tools);
//! # Ok(())
//! # }
//! ```

use crate::core::platform::container::arsenal::{Armament, ArsenalError};
use http::{HeaderName, HeaderValue};
use rmcp::model::{CallToolRequestParams, CallToolResult, ClientConfig, ServerPeerInfo, Tool};
use rmcp::service::{ClientInitializeError, RunningService};
use rmcp::transport::streamable_http_client::{
    StreamableHttpClientTransport, StreamableHttpClientTransportConfig,
};
use rmcp::transport::{ConfigureCommandExt, TokioChildProcess};
use rmcp::{RoleClient, ServiceError, ServiceExt};
use serde_json::Value;
use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;
use tokio::process::Command;
use tokio::time::timeout;
use zeroize::{Zeroize, ZeroizeOnDrop};

/// Bounded timeout wrapped around the ENTIRE Streamable-HTTP connect +
/// `initialize -> notifications/initialized` handshake (T-12.1-06) — mirrors
/// `crates/audit-mcp/src/etherscan.rs`'s spawn+handshake timeout wrap. A
/// hung/unreachable remote server must fold to a typed `ArsenalError::Timeout`,
/// never hang the caller indefinitely.
const STREAMABLE_HTTP_HANDSHAKE_TIMEOUT: Duration = Duration::from_secs(30);

/// The credentials a remote MCP client was configured with (the bearer token
/// and every custom-header value), held only so server-controlled error text
/// can have them removed by exact match before it reaches an `ArsenalError`
/// (SEC-09, D-07).
///
/// Deliberately implements none of `Debug`, `Display`, `Clone` or `Serialize`,
/// so no `{:?}`, log line or serialiser can print the values; it derives only
/// `Zeroize` and `ZeroizeOnDrop`, so the memory is wiped when the client drops.
/// This mirrors `BearerToken` in `mcp_streamable_http_adapter.rs`. Values are
/// kept longest first, so a secret that contains another is replaced whole.
#[derive(Default, Zeroize, ZeroizeOnDrop)]
struct RemoteSecrets(Vec<String>);

impl RemoteSecrets {
    /// Collects the secrets out of a connect call's arguments.
    ///
    /// Keeps the bearer token when non-empty and every custom-header value that
    /// is valid UTF-8 and non-empty (an empty secret would match everywhere, and
    /// a non-UTF-8 value cannot appear in text), drops duplicates, and sorts the
    /// result longest first.
    fn from_connect_args(
        bearer_token: Option<&str>,
        custom_headers: Option<&HashMap<HeaderName, HeaderValue>>,
    ) -> Self {
        let mut values: Vec<String> = bearer_token
            .into_iter()
            .map(str::to_owned)
            .chain(
                custom_headers
                    .into_iter()
                    .flat_map(HashMap::values)
                    .filter_map(|v| std::str::from_utf8(v.as_bytes()).ok())
                    .map(str::to_owned),
            )
            .filter(|v| !v.is_empty())
            .collect();
        values.sort_by(|a, b| b.len().cmp(&a.len()).then_with(|| a.cmp(b)));
        values.dedup();
        Self(values)
    }

    /// The carried secrets, longest first.
    fn iter(&self) -> impl Iterator<Item = &str> {
        self.0.iter().map(String::as_str)
    }
}

/// Makes server-controlled error text safe to embed in an `ArsenalError`
/// (SEC-09, D-07): every carried secret is removed by exact match, then
/// credential-shaped patterns are removed, and only then is the text bounded to
/// `RESPONSE_EXCERPT_CHAR_BUDGET` (512) characters.
///
/// The order is load-bearing: redact, then bound. Bounding first can cut a
/// secret at the boundary and leave its prefix in the output, so a secret
/// starting near character 512 would leak. The bound counts characters (Unicode
/// scalar values), not bytes. Exact matching is a byte-exact, case-sensitive
/// substring match, so an encoded or case-altered echo of a secret is left to
/// the pattern pass.
fn sanitize_remote_text(text: &str, secrets: &RemoteSecrets) -> String {
    let exact = secrets.iter().fold(text.to_owned(), |acc, secret| {
        paladin_llm::redaction::redact_credentials(&acc, secret)
    });
    let redacted = paladin_llm::redaction::redact_secret_patterns(&exact);
    paladin_llm::redaction::bounded_excerpt(
        &redacted,
        paladin_llm::redaction::RESPONSE_EXCERPT_CHAR_BUDGET,
    )
}

/// MCP client for interacting with tool servers, backed by the official
/// `rmcp` SDK.
///
/// Wraps an already-`serve()`d rmcp peer/service. Connection, the full
/// `initialize -> notifications/initialized` handshake, and capability
/// negotiation all happen inside the `connect_*` constructors via
/// `rmcp::ServiceExt::serve()` — never hand-rolled here (D-04).
#[doc(hidden)]
pub struct MCPClient {
    /// The running rmcp client-role service (post-handshake).
    running: RunningService<RoleClient, ClientConfig>,
    /// The credentials this client was configured with, used only to redact
    /// server-controlled error text (SEC-09, D-07). Never formatted or logged.
    secrets: RemoteSecrets,
}

impl MCPClient {
    /// Spawns `command` with `args` as a subprocess and performs the full MCP
    /// stdio handshake: `initialize -> notifications/initialized` (D-04).
    ///
    /// # Errors
    ///
    /// Returns `ArsenalError::TransportError` if the subprocess fails to
    /// spawn, or `ArsenalError::ProtocolError` if the MCP handshake fails. The
    /// handshake error text comes from the server and is redacted and bounded
    /// to 512 characters.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use paladin::infrastructure::adapters::arsenal::mcp_protocol::MCPClient;
    /// # async fn example() -> Result<(), Box<dyn std::error::Error>> {
    /// let client = MCPClient::connect_stdio("python3", &["server.py".to_string()]).await?;
    /// let _ = client.server_capabilities();
    /// # Ok(())
    /// # }
    /// ```
    pub async fn connect_stdio(command: &str, args: &[String]) -> Result<Self, ArsenalError> {
        let owned_args = args.to_vec();
        let transport = TokioChildProcess::new(Command::new(command).configure(|cmd| {
            cmd.args(&owned_args);
        }))
        .map_err(|e| ArsenalError::TransportError(format!("failed to spawn MCP server: {e}")))?;

        let running = ClientConfig::default()
            .serve(transport)
            .await
            .map_err(|e| {
                ArsenalError::ProtocolError(format!(
                    "MCP handshake failed: {}",
                    sanitize_remote_text(&e.to_string(), &RemoteSecrets::default())
                ))
            })?;

        Ok(Self {
            running,
            secrets: RemoteSecrets::default(),
        })
    }

    /// Connects to a remote Streamable-HTTP MCP server (D-02 remote half),
    /// authenticating via an optional bearer token (D-03) and/or custom
    /// headers, then performs the same full `initialize ->
    /// notifications/initialized` handshake (D-04) as [`Self::connect_stdio`]
    /// — just over a different transport. The entire connect+handshake is
    /// wrapped in a bounded timeout (T-12.1-06), using the default
    /// [`STREAMABLE_HTTP_HANDSHAKE_TIMEOUT`] bound.
    ///
    /// `bearer_token`, if provided, must NOT include a `"Bearer "` prefix —
    /// rmcp's `auth_header()` adds it internally via reqwest's
    /// `.bearer_auth()`. Passing an already-prefixed token double-prefixes
    /// and breaks auth (RESEARCH.md Anti-Patterns).
    ///
    /// Redirects are never followed, same-origin or cross-origin (D-06): a 3xx
    /// answer fails the handshake with an `ArsenalError::ProtocolError` whose
    /// text names the status (for example `HTTP 307 Temporary Redirect`), and
    /// the bearer token and custom headers are sent only to `uri`. Configure
    /// the final URL of the MCP endpoint, not one that redirects.
    ///
    /// This is a thin delegation to
    /// [`Self::connect_streamable_http_with_timeout`] with the default bound;
    /// see that method if a caller needs an explicit, shorter handshake
    /// bound (e.g. tests).
    ///
    /// # Errors
    ///
    /// - `ArsenalError::AuthFailed` if the server rejects the connection with
    ///   an auth/credential-shaped error (401/403).
    /// - `ArsenalError::Timeout` if connect+handshake exceeds the bounded
    ///   timeout.
    /// - `ArsenalError::ProtocolError`/`ArsenalError::TransportError` for any
    ///   other handshake/transport fault.
    ///
    /// Error text that came from the server is redacted (the configured bearer
    /// token and custom-header values by exact match, then credential-shaped
    /// patterns) and then bounded to 512 characters.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use paladin::infrastructure::adapters::arsenal::mcp_protocol::MCPClient;
    /// # async fn example() -> Result<(), Box<dyn std::error::Error>> {
    /// let client = MCPClient::connect_streamable_http(
    ///     "https://mcp.example.com/mcp",
    ///     Some("my-bearer-token"),
    ///     None,
    /// )
    /// .await?;
    /// let _ = client.server_capabilities();
    /// # Ok(())
    /// # }
    /// ```
    pub async fn connect_streamable_http(
        uri: &str,
        bearer_token: Option<&str>,
        custom_headers: Option<HashMap<HeaderName, HeaderValue>>,
    ) -> Result<Self, ArsenalError> {
        Self::connect_streamable_http_with_timeout(
            uri,
            bearer_token,
            custom_headers,
            STREAMABLE_HTTP_HANDSHAKE_TIMEOUT,
        )
        .await
    }

    /// Same as [`Self::connect_streamable_http`], but with an explicit,
    /// caller-supplied bound on the connect+handshake instead of the default
    /// [`STREAMABLE_HTTP_HANDSHAKE_TIMEOUT`].
    ///
    /// This is the test seam for the handshake-timeout failure mode: the
    /// default bound is 30 seconds and has no other way to be shortened, so a
    /// caller (test or otherwise) that needs a tight bound — e.g. to prove a
    /// never-responding server fails fast rather than hanging — passes a
    /// short `handshake_timeout` here instead of waiting out the default.
    /// [`Self::connect_streamable_http`] is the default-bound form for every
    /// production caller and delegates to this method unchanged.
    ///
    /// The HTTP client is built by Paladin and never follows a redirect: a 3xx
    /// answer fails the handshake with an `ArsenalError::ProtocolError` whose
    /// text names the status, and no credential is replayed to a redirect
    /// target (D-06).
    ///
    /// # Errors
    ///
    /// - `ArsenalError::Timeout` if connect+handshake exceeds
    ///   `handshake_timeout`.
    /// - `ArsenalError::AuthFailed` if the server rejects the connection with
    ///   an auth/credential-shaped error (401/403).
    /// - `ArsenalError::ProtocolError`/`ArsenalError::TransportError` for any
    ///   other handshake/transport fault.
    ///
    /// Error text that came from the server is redacted (the configured bearer
    /// token and custom-header values by exact match, then credential-shaped
    /// patterns) and then bounded to 512 characters.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use paladin::infrastructure::adapters::arsenal::mcp_protocol::MCPClient;
    /// # use std::time::Duration;
    /// # async fn example() -> Result<(), Box<dyn std::error::Error>> {
    /// let client = MCPClient::connect_streamable_http_with_timeout(
    ///     "https://mcp.example.com/mcp",
    ///     Some("my-bearer-token"),
    ///     None,
    ///     Duration::from_millis(200),
    /// )
    /// .await?;
    /// let _ = client.server_capabilities();
    /// # Ok(())
    /// # }
    /// ```
    pub async fn connect_streamable_http_with_timeout(
        uri: &str,
        bearer_token: Option<&str>,
        custom_headers: Option<HashMap<HeaderName, HeaderValue>>,
        handshake_timeout: Duration,
    ) -> Result<Self, ArsenalError> {
        // D-07: remember the credentials (before `custom_headers` moves into
        // the config) so server error text can be redacted by exact match.
        let secrets = RemoteSecrets::from_connect_args(bearer_token, custom_headers.as_ref());
        let config = build_streamable_http_config(uri, bearer_token, custom_headers);
        // D-06: Paladin builds the HTTP client (no redirect is ever followed)
        // instead of letting rmcp build its own default one.
        let client = build_mcp_http_client()?;

        let served = timeout(handshake_timeout, async {
            // `reqwest_mcp` is an aliased dependency on rmcp's OWN pinned
            // reqwest major version (0.13.x) — see Cargo.toml comment; this
            // crate's plain `reqwest` name is a different (0.12.x) instance
            // and does NOT implement rmcp's `StreamableHttpClient` trait.
            // rmcp's default client follows same-origin 307/308 redirects and
            // replays the bearer token and every custom header to the target;
            // handing rmcp a Paladin-built client instead keeps the
            // credential-bearing client on the house no-redirect rule (D-06).
            let transport = StreamableHttpClientTransport::with_client(client, config);
            ClientConfig::default().serve(transport).await
        })
        .await;

        match served {
            Ok(Ok(running)) => Ok(Self { running, secrets }),
            Ok(Err(e)) => Err(map_streamable_http_connect_error(e, &secrets)),
            Err(_elapsed) => Err(ArsenalError::Timeout(handshake_timeout.as_secs())),
        }
    }

    /// Server capabilities negotiated during `initialize` (D-04) — the peer
    /// info rmcp captured during the handshake performed by `connect_stdio`.
    /// Previously an always-`None`, `#[allow(dead_code)]` field in the
    /// hand-rolled engine; now genuinely populated.
    ///
    /// The value is rmcp 3's [`ServerPeerInfo`], whose `server_info` is an
    /// `Option<Implementation>` (it was a required field in rmcp 2); read it
    /// with `.server_info.as_ref()`.
    pub fn server_capabilities(&self) -> Option<Arc<ServerPeerInfo>> {
        self.running.peer_info()
    }

    /// Discovers available tools from the server via `tools/list`.
    ///
    /// Uses rmcp's `list_all_tools()`, which pages through `tools/list`
    /// automatically until the server reports no further cursor.
    ///
    /// # Errors
    ///
    /// Returns `ArsenalError` if communication fails or the server rejects
    /// the request. Error text from the server is redacted and bounded to 512
    /// characters.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use paladin::infrastructure::adapters::arsenal::mcp_protocol::MCPClient;
    /// # async fn example(client: MCPClient) -> Result<(), Box<dyn std::error::Error>> {
    /// let tools = client.discover_tools().await?;
    /// for tool in tools {
    ///     println!("Found tool: {}", tool.name);
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub async fn discover_tools(&self) -> Result<Vec<Armament>, ArsenalError> {
        let tools = self
            .running
            .list_all_tools()
            .await
            .map_err(|e| map_service_error(e, &self.secrets))?;

        Ok(tools.into_iter().map(tool_to_armament).collect())
    }

    /// Invokes a tool on the server via `tools/call`.
    ///
    /// # Errors
    ///
    /// Returns `ArsenalError` if communication fails, the server reports a
    /// tool-execution error, or the result carries no usable content. Error
    /// text from the server is redacted and bounded to 512 characters.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use paladin::infrastructure::adapters::arsenal::mcp_protocol::MCPClient;
    /// # use std::collections::HashMap;
    /// # use serde_json::Value;
    /// # async fn example(client: MCPClient) -> Result<(), Box<dyn std::error::Error>> {
    /// let mut args = HashMap::new();
    /// args.insert("query".to_string(), Value::String("Rust".to_string()));
    /// let result = client.invoke_tool("web_search", args).await?;
    /// # Ok(())
    /// # }
    /// ```
    pub async fn invoke_tool(
        &self,
        tool_name: &str,
        arguments: HashMap<String, Value>,
    ) -> Result<Value, ArsenalError> {
        let params = CallToolRequestParams::new(tool_name.to_string())
            .with_arguments(serde_json::Map::from_iter(arguments));

        let result = self
            .running
            .call_tool(params)
            .await
            .map_err(|e| map_service_error(e, &self.secrets))?;

        if result.is_error.unwrap_or(false) {
            return Err(map_tool_result_error(&result, &self.secrets));
        }

        extract_tool_result_value(&result)
    }
}

/// Convert an rmcp `Tool` (from `tools/list`) into Paladin's domain
/// `Armament`, extracting `required` parameter names from the JSON Schema
/// (mirrors the extraction the hand-rolled engine used to do from `ToolInfo`).
fn tool_to_armament(tool: Tool) -> Armament {
    let parameters = Value::Object((*tool.input_schema).clone());
    let required_params = parameters
        .get("required")
        .and_then(|r| r.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|v| v.as_str().map(String::from))
                .collect()
        })
        .unwrap_or_default();

    Armament {
        name: tool.name.to_string(),
        description: tool.description.map(|d| d.to_string()).unwrap_or_default(),
        parameters,
        required_params,
    }
}

/// Builds the HTTP client handed to rmcp's Streamable-HTTP transport.
///
/// It makes the same builder calls rmcp 3.12's own default client makes (idle
/// connection pooling off, which avoids Delayed-ACK stalls), with the redirect
/// policy replaced by `Policy::none()`: no 3xx is followed, same-origin or
/// cross-origin, so the `Authorization` header, custom headers and session id
/// are never replayed to a redirect target (D-06, the house rule in
/// `.github/instructions/security.instructions.md`). A 3xx answer therefore
/// reaches rmcp as an ordinary error response and fails the handshake.
///
/// It is a stock reqwest client, so rmcp's own reqwest client implementation
/// still enforces the three response limits ([`MCP_MAX_JSON_RESPONSE_BYTES`],
/// [`MCP_MAX_ERROR_RESPONSE_BYTES`], [`MCP_MAX_SSE_EVENT_BYTES`]) and Paladin
/// reads no response body itself (D-03).
///
/// # Errors
///
/// Returns `ArsenalError::TransportError` if the client cannot be built.
fn build_mcp_http_client() -> Result<reqwest_mcp::Client, ArsenalError> {
    reqwest_mcp::Client::builder()
        .pool_max_idle_per_host(0)
        .redirect(reqwest_mcp::redirect::Policy::none())
        .build()
        .map_err(|e| ArsenalError::TransportError(format!("failed to build MCP HTTP client: {e}")))
}

/// Largest complete `application/json` response body (16 MiB) the Arsenal MCP
/// client accepts. Equals rmcp 3.12's default; it is pinned here so a
/// `cargo update -p rmcp` under the caret requirement cannot move it, and it is
/// enforced by rmcp's own reqwest client implementation (RUSTSEC-2026-0462,
/// SEC-08). The cap is an inclusive byte count: exactly this many bytes pass.
const MCP_MAX_JSON_RESPONSE_BYTES: usize = 16 * 1024 * 1024;

/// Largest diagnostic prefix (64 KiB) kept from a non-success HTTP response
/// body. Equals rmcp 3.12's default; pinned here so a `cargo update -p rmcp`
/// under the caret requirement cannot move it, and enforced by rmcp's own
/// reqwest client implementation (RUSTSEC-2026-0462, SEC-08).
const MCP_MAX_ERROR_RESPONSE_BYTES: usize = 64 * 1024;

/// Largest single SSE event (16 MiB) the Arsenal MCP client accepts. Equals
/// rmcp 3.12's default; pinned here so a `cargo update -p rmcp` under the caret
/// requirement cannot move it, and enforced by rmcp's own reqwest client
/// implementation (RUSTSEC-2026-0462, SEC-08).
const MCP_MAX_SSE_EVENT_BYTES: usize = 16 * 1024 * 1024;

/// Pure config builder for the Streamable-HTTP transport — separated from
/// [`MCPClient::connect_streamable_http`] so unit tests can assert
/// header-wiring behavior (no manual `"Bearer "` prefix, custom headers
/// applied) WITHOUT making a real network connection.
///
/// The config also pins rmcp's three response-size limits to Paladin's own
/// constants ([`MCP_MAX_JSON_RESPONSE_BYTES`], [`MCP_MAX_ERROR_RESPONSE_BYTES`]
/// and [`MCP_MAX_SSE_EVENT_BYTES`]) through rmcp's builder methods, so an
/// endless or oversized server response is cut off at a bound Paladin chose
/// (SEC-08, D-03).
fn build_streamable_http_config(
    uri: &str,
    bearer_token: Option<&str>,
    custom_headers: Option<HashMap<HeaderName, HeaderValue>>,
) -> StreamableHttpClientTransportConfig {
    let mut config = StreamableHttpClientTransportConfig::with_uri(uri.to_string());
    if let Some(token) = bearer_token {
        // Deliberately NOT prefixed with "Bearer " -- rmcp's auth_header()
        // sends it via reqwest's .bearer_auth(), which adds the prefix
        // itself (RESEARCH.md Anti-Patterns).
        config = config.auth_header(token);
    }
    if let Some(headers) = custom_headers {
        config = config.custom_headers(headers);
    }
    config
        .max_json_response_size(MCP_MAX_JSON_RESPONSE_BYTES)
        .max_error_response_size(MCP_MAX_ERROR_RESPONSE_BYTES)
        .max_sse_event_size(MCP_MAX_SSE_EVENT_BYTES)
}

/// Map an rmcp client-initialize error (from `.serve()` on the
/// Streamable-HTTP transport) to a fail-loud `ArsenalError`, distinguishing
/// an auth/credential rejection (401/403-shaped) from a general
/// transport/protocol fault (T-12.1-06/D-03).
///
/// Classification runs on the raw rmcp text, so a 401/403 still maps to
/// `AuthFailed`; only the sanitised text (redacted, then bounded, D-07) is
/// embedded in the returned error.
fn map_streamable_http_connect_error(
    e: ClientInitializeError,
    secrets: &RemoteSecrets,
) -> ArsenalError {
    let raw = e.to_string();
    let is_auth_failure = looks_like_auth_failure(&raw);
    let sanitized = sanitize_remote_text(&raw, secrets);
    if is_auth_failure {
        ArsenalError::AuthFailed(sanitized)
    } else {
        ArsenalError::ProtocolError(format!("MCP handshake failed: {sanitized}"))
    }
}

/// Heuristic: does an error string indicate a credential/authorization
/// rejection (vs. a general transport/reachability fault)? Mirrors
/// `crates/audit-mcp/src/etherscan.rs::looks_like_auth_failure` — reuse the
/// same heuristic rather than inventing a second one in this workspace.
fn looks_like_auth_failure(msg: &str) -> bool {
    let lower = msg.to_lowercase();
    lower.contains("401")
        || lower.contains("403")
        || lower.contains("unauthorized")
        || lower.contains("forbidden")
        || lower.contains("auth")
        || lower.contains("api key")
        || lower.contains("apikey")
}

/// Map an rmcp transport/service error to a fail-loud `ArsenalError`, never
/// panicking on an unexpected variant (T-12.1-01). Text that came from the
/// server is redacted and bounded first (SEC-09, D-07).
fn map_service_error(e: ServiceError, secrets: &RemoteSecrets) -> ArsenalError {
    match e {
        ServiceError::Timeout { timeout } => ArsenalError::Timeout(timeout.as_secs()),
        ServiceError::TransportSend(err) => {
            ArsenalError::TransportError(sanitize_remote_text(&err.to_string(), secrets))
        }
        ServiceError::TransportClosed => {
            ArsenalError::TransportError("MCP transport closed".to_string())
        }
        other => ArsenalError::ProtocolError(sanitize_remote_text(&other.to_string(), secrets)),
    }
}

/// Map a tool result flagged `is_error` to a fail-loud `ArsenalError`,
/// surfacing the server's own error text after it is redacted and bounded
/// (SEC-09, D-07).
fn map_tool_result_error(result: &CallToolResult, secrets: &RemoteSecrets) -> ArsenalError {
    let text = result
        .content
        .iter()
        .find_map(|block| block.as_text().map(|t| t.text.as_str()))
        .unwrap_or("MCP tool reported an error");
    ArsenalError::ProtocolError(sanitize_remote_text(text, secrets))
}

/// Extract a usable `Value` from a successful tool result: prefer structured
/// content, else surface the first text content block in the same
/// `{"type": "text", "text": ...}` shape the hand-rolled engine returned
/// (keeps existing callers' `result.get("text")`-style access unchanged).
fn extract_tool_result_value(result: &CallToolResult) -> Result<Value, ArsenalError> {
    if let Some(structured) = &result.structured_content {
        return Ok(structured.clone());
    }

    let text = result
        .content
        .iter()
        .find_map(|block| block.as_text().map(|t| t.text.clone()));

    match text {
        Some(text) => Ok(serde_json::json!({ "type": "text", "text": text })),
        None => Err(ArsenalError::ProtocolError(
            "MCP tool result contained no text or structured content".to_string(),
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rmcp::model::ContentBlock;

    #[test]
    fn tool_to_armament_extracts_required_params() {
        let schema = serde_json::json!({
            "type": "object",
            "properties": {"operation": {"type": "string"}},
            "required": ["operation"]
        })
        .as_object()
        .expect("object")
        .clone();
        let tool = Tool::new("calculator", "Basic calculator", schema);

        let armament = tool_to_armament(tool);
        assert_eq!(armament.name, "calculator");
        assert_eq!(armament.description, "Basic calculator");
        assert_eq!(armament.required_params, vec!["operation".to_string()]);
    }

    #[test]
    fn tool_to_armament_defaults_missing_description() {
        let schema = serde_json::json!({"type": "object"})
            .as_object()
            .expect("object")
            .clone();
        let tool = Tool::new_with_raw("no_desc", None, schema);

        let armament = tool_to_armament(tool);
        assert_eq!(armament.description, "");
        assert!(armament.required_params.is_empty());
    }

    #[test]
    fn extract_tool_result_value_prefers_structured_content() {
        let result = CallToolResult::structured(serde_json::json!({"answer": 42}));
        let value = extract_tool_result_value(&result).expect("value");
        assert_eq!(value, serde_json::json!({"answer": 42}));
    }

    #[test]
    fn extract_tool_result_value_falls_back_to_text_block() {
        let result = CallToolResult::success(vec![ContentBlock::text("Echo: hi")]);
        let value = extract_tool_result_value(&result).expect("value");
        assert_eq!(value["text"], "Echo: hi");
    }

    #[test]
    fn extract_tool_result_value_fails_loud_when_empty() {
        let result = CallToolResult::success(vec![]);
        assert!(extract_tool_result_value(&result).is_err());
    }

    #[test]
    fn map_tool_result_error_surfaces_server_text() {
        let result = CallToolResult::error(vec![ContentBlock::text("no rows matched")]);
        let err = map_tool_result_error(&result, &RemoteSecrets::default());
        assert!(err.to_string().contains("no rows matched"));
    }

    // --- SEC-09 / D-07: redact (exact, then pattern), then bound ---

    /// Builds a secret set from a bearer token and header values, the way a
    /// connect call does.
    fn secrets_from(bearer: Option<&str>, header_values: &[&str]) -> RemoteSecrets {
        let headers: HashMap<HeaderName, HeaderValue> = header_values
            .iter()
            .enumerate()
            .map(|(i, v)| {
                let name = HeaderName::from_bytes(format!("x-test-{i}").as_bytes())
                    .expect("valid header name");
                (name, HeaderValue::from_str(v).expect("valid header value"))
            })
            .collect();
        RemoteSecrets::from_connect_args(bearer, Some(&headers))
    }

    #[test]
    fn sanitize_remote_text_redacts_secret_straddling_the_bound_before_bounding() {
        // The secret starts at character 505, so the 512-character bound would
        // keep exactly its first 7 characters if it ran before redaction.
        const SECRET: &str = "opaqueMcpSecret7Q2wZ";
        let text = format!("{}{}{}", "x".repeat(505), SECRET, "y".repeat(100));
        let secrets = secrets_from(Some(SECRET), &[]);

        let out = sanitize_remote_text(&text, &secrets);

        assert!(!out.contains(SECRET), "the secret survived: {out}");
        assert!(
            !out.contains(&SECRET[..7]),
            "a 7-character prefix of the secret survived the bound: {out}"
        );
    }

    #[test]
    fn sanitize_remote_text_redacts_exact_opaque_header_value() {
        const VALUE: &str = "hdr-value-9Kq3";
        let secrets = secrets_from(None, &[VALUE]);

        let out = sanitize_remote_text(&format!("rejected header {VALUE} today"), &secrets);

        assert!(!out.contains(VALUE), "the header value survived: {out}");
        assert!(out.contains("rejected header"), "context was lost: {out}");
    }

    #[test]
    fn sanitize_remote_text_redacts_patterns_without_configured_secrets() {
        let out = sanitize_remote_text(
            "sent Bearer abc123 and sk-live-ZZZZ and key=abcd1234 end",
            &RemoteSecrets::default(),
        );

        assert!(!out.contains("abc123"), "bearer value survived: {out}");
        assert!(!out.contains("live-ZZZZ"), "sk- value survived: {out}");
        assert!(!out.contains("abcd1234"), "key= value survived: {out}");
    }

    #[test]
    fn sanitize_remote_text_bounds_to_512_chars() {
        let text = "p".repeat(100 * 1024);

        let out = sanitize_remote_text(&text, &RemoteSecrets::default());

        assert!(out.chars().count() < 600, "not bounded: {}", out.len());
        assert!(out.contains("[truncated,"), "no elision marker: {out}");
    }

    #[test]
    fn remote_secrets_and_sanitize_handle_empty_input() {
        let mut headers = HashMap::new();
        headers.insert(
            HeaderName::from_static("x-empty"),
            HeaderValue::from_static(""),
        );
        headers.insert(
            HeaderName::from_static("x-binary"),
            HeaderValue::from_bytes(&[0xff, 0xfe]).expect("opaque bytes are a valid header value"),
        );

        assert_eq!(
            RemoteSecrets::from_connect_args(Some(""), Some(&headers))
                .iter()
                .count(),
            0
        );
        assert_eq!(
            RemoteSecrets::from_connect_args(None, None).iter().count(),
            0
        );
        assert_eq!(RemoteSecrets::default().iter().count(), 0);
        let empty = RemoteSecrets::from_connect_args(Some(""), Some(&headers));
        assert_eq!(sanitize_remote_text("", &empty), "");
        assert_eq!(sanitize_remote_text("abc", &empty), "abc");
    }

    #[test]
    fn sanitize_remote_text_counts_chars_not_bytes() {
        let text = "\u{e9}".repeat(600);

        let out = sanitize_remote_text(&text, &RemoteSecrets::default());

        assert!(out.starts_with(&"\u{e9}".repeat(512)));
        assert!(
            !out.starts_with(&"\u{e9}".repeat(513)),
            "the bound kept more than 512 characters"
        );
        assert!(out.contains("[truncated, 1200 total bytes]"), "{out}");
    }

    #[test]
    fn sanitize_remote_text_redacts_longer_overlapping_secret_first() {
        let secrets = secrets_from(Some("abc123"), &["abc123-extended"]);

        let out = sanitize_remote_text("x abc123-extended y", &secrets);

        assert!(!out.contains("abc123"), "short secret survived: {out}");
        assert!(
            !out.contains("-extended"),
            "the longer secret was split: {out}"
        );
    }

    // --- Streamable-HTTP transport (D-02/D-03/T-12.1-06) ---

    #[test]
    fn build_streamable_http_config_sends_bearer_token_without_manual_prefix() {
        // rmcp's auth_header() adds the "Bearer " prefix internally via
        // reqwest's .bearer_auth() -- passing an already-prefixed token would
        // double-prefix and break auth (RESEARCH.md Anti-Patterns).
        let config =
            build_streamable_http_config("http://localhost:1234/mcp", Some("raw-token-abc"), None);
        assert_eq!(config.auth_header.as_deref(), Some("raw-token-abc"));
    }

    #[test]
    fn build_streamable_http_config_omits_auth_header_when_no_token_given() {
        let config = build_streamable_http_config("http://localhost:1234/mcp", None, None);
        assert!(config.auth_header.is_none());
    }

    #[test]
    fn build_streamable_http_config_applies_custom_headers() {
        let mut headers = HashMap::new();
        headers.insert(
            HeaderName::from_static("x-custom-header"),
            HeaderValue::from_static("custom-value"),
        );
        let config =
            build_streamable_http_config("http://localhost:1234/mcp", None, Some(headers.clone()));
        assert_eq!(config.custom_headers, headers);
    }

    #[test]
    fn build_streamable_http_config_pins_response_size_limits() {
        // SEC-08 / D-03: the three limits are Paladin's own literals, so a
        // caret update of rmcp cannot move them.
        let config = build_streamable_http_config("http://localhost:1234/mcp", None, None);
        assert_eq!(config.max_json_response_size, 16_777_216);
        assert_eq!(config.max_error_response_size, 65_536);
        assert_eq!(config.max_sse_event_size, 16_777_216);
    }

    #[test]
    fn looks_like_auth_failure_detects_401_403_and_auth_keywords() {
        assert!(looks_like_auth_failure(
            "HTTP 401 Unauthorized: token invalid"
        ));
        assert!(looks_like_auth_failure("HTTP 403 Forbidden"));
        assert!(looks_like_auth_failure("missing api key"));
        assert!(!looks_like_auth_failure("connection refused"));
        assert!(!looks_like_auth_failure("request timed out"));
    }

    #[tokio::test]
    async fn connect_streamable_http_maps_401_to_auth_failed() {
        let mut server = mockito::Server::new_async().await;
        let _m = server
            .mock("POST", "/mcp")
            .with_status(401)
            .create_async()
            .await;
        let uri = format!("{}/mcp", server.url());

        let result = MCPClient::connect_streamable_http(&uri, Some("bad-token"), None).await;

        match result {
            Err(ArsenalError::AuthFailed(msg)) => {
                assert!(msg.contains("401"), "expected '401' in error text: {msg}");
            }
            Err(other) => panic!("expected AuthFailed, got a different ArsenalError: {other}"),
            Ok(_) => panic!("expected connect to fail against a 401-only mock server"),
        }
    }

    #[tokio::test]
    async fn connect_streamable_http_folds_unreachable_endpoint_to_typed_error_not_panic() {
        // Port 1 is reserved/unassigned -- connection is refused immediately,
        // so this proves the failure path never panics without waiting out
        // the full handshake timeout.
        let result = MCPClient::connect_streamable_http("http://127.0.0.1:1/mcp", None, None).await;
        assert!(result.is_err());
    }
}

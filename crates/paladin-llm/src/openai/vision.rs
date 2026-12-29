//! OpenAI Vision Extension
//!
//! Extends [`OpenAIAdapter`] with vision capabilities for multimodal requests.
//! Supports GPT-4o, GPT-4 Vision Preview, and GPT-4o-mini models.
//!
//! # Configuration
//!
//! Vision behaviour is controlled by [`VisionConfig`], which falls back to
//! [`VisionConfig::default`] when not explicitly provided.

use async_trait::async_trait;
use base64::{Engine as _, engine::general_purpose};
use chrono::Utc;
use reqwest::StatusCode;
use serde::{Deserialize, Serialize};
use std::path::Path;
use tokio::fs;

use paladin_core::platform::container::vision::{
    ImageDetail, VisionContent, VisionError, VisionRequest,
};
use paladin_ports::output::llm_port::{
    FinishReason, LlmError, LlmRequest, LlmResponse, TokenUsage,
};
use paladin_ports::output::vision_llm_port::VisionCapableLlm;
use paladin_ports::output::vision_port::{VisionPort, VisionResult, VisionTokenUsage};

use super::adapter::{OPENAI_PROVIDER, OpenAIAdapter};
use super::responses::{self, request::MIN_OUTPUT_TOKENS};
use super::wire::wire_for;
use crate::registry::OpenAiWire;
use crate::sampling::RequestNotes;

// ── VisionConfig types ───────────────────────────────────────────────────────

/// Retry configuration for vision API calls.
#[derive(Debug, Clone)]
pub struct VisionRetryConfig {
    /// Maximum number of retry attempts for transient errors.
    pub max_retries: u32,
    /// Initial backoff delay in milliseconds.
    pub initial_backoff_ms: u64,
    /// Multiplier for exponential backoff (e.g., 2.0 for doubling).
    pub backoff_multiplier: f64,
}

impl Default for VisionRetryConfig {
    fn default() -> Self {
        Self {
            max_retries: 3,
            initial_backoff_ms: 1000,
            backoff_multiplier: 2.0,
        }
    }
}

/// Configuration for a single vision provider.
#[derive(Debug, Clone)]
pub struct VisionProviderConfig {
    /// Maximum tokens to request in vision responses.
    pub max_tokens: usize,
}

impl Default for VisionProviderConfig {
    fn default() -> Self {
        Self { max_tokens: 4096 }
    }
}

/// Configuration for vision capabilities (multi-modal image analysis).
#[derive(Debug, Clone, Default)]
pub struct VisionConfig {
    /// Retry configuration for vision API calls.
    pub retry: VisionRetryConfig,
    /// OpenAI vision provider configuration.
    pub openai: VisionProviderConfig,
    /// Anthropic vision provider configuration.
    pub anthropic: VisionProviderConfig,
}

// ── OpenAI vision message types ──────────────────────────────────────────────

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(tag = "type", rename_all = "snake_case")]
enum OpenAIContentPart {
    Text { text: String },
    ImageUrl { image_url: OpenAIImageUrl },
}

#[derive(Debug, Serialize, Deserialize, Clone)]
struct OpenAIImageUrl {
    url: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    detail: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
struct OpenAIVisionMessage {
    role: String,
    content: Vec<OpenAIContentPart>,
}

// ── Responses-wire vision body (plan 66-08) ──────────────────────────────────

/// One part of a Responses-wire vision turn: text or an image.
///
/// The Responses `input` takes `input_text` and `input_image` parts, where Chat Completions takes
/// `text` and `image_url`. `input_image` carries its URL (or a `data:` URL for base64 and file
/// images) directly as `image_url`, and `detail` is always present: `auto`, `low` or `high`.
#[derive(Debug, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum ResponsesVisionPart {
    InputText {
        text: String,
    },
    InputImage {
        image_url: String,
        detail: &'static str,
    },
}

/// The single user turn of a Responses-wire vision request.
#[derive(Debug, Serialize)]
struct ResponsesVisionMessage {
    role: &'static str,
    content: Vec<ResponsesVisionPart>,
}

/// The body POSTed to `<base>/responses` for a vision call.
///
/// Like the text body ([`responses::request::ResponsesRequest`]) it has no field for chaining
/// (`previous_response_id`, `conversation`), `background`, tools or stop, and `store` is private
/// and set to `false` by [`ResponsesVisionRequest::new`] alone: an image sent to OpenAI is not
/// retained by default (RESP-03, D-05). `max_output_tokens` is present only when the caller set
/// an output cap; the adapter's configured chat default never reaches this wire (D-20).
#[derive(Debug, Serialize)]
struct ResponsesVisionRequest {
    model: String,
    input: Vec<ResponsesVisionMessage>,
    store: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    max_output_tokens: Option<u32>,
}

impl ResponsesVisionRequest {
    fn new(model: &str, content: Vec<ResponsesVisionPart>, max_output_tokens: Option<u32>) -> Self {
        Self {
            model: model.to_string(),
            input: vec![ResponsesVisionMessage {
                role: "user",
                content,
            }],
            store: false,
            max_output_tokens,
        }
    }
}

/// Vision-capable models supported by OpenAI.
const VISION_MODELS: &[&str] = &[
    "gpt-4o",
    "gpt-4o-mini",
    "gpt-4-vision-preview",
    "gpt-4-turbo",
    "gpt-4-turbo-2024-04-09",
];

#[derive(Debug, Serialize)]
struct OpenAIVisionApiRequest {
    model: String,
    messages: Vec<OpenAIVisionMessage>,
    /// The output-token limit. Paladin calls it `max_tokens`; the OpenAI wire key is
    /// `max_completion_tokens` for every model (owner decision 2026-10-17, UAT test 5, G-50-5b),
    /// the same name the chat path sends. Acceptance was measured for `gpt-5.4-nano` and
    /// `gpt-4o-mini` (2026-10-15) and for the 17 further ids seeded on 2026-10-20, on the chat
    /// path; the vision path itself was not probed.
    #[serde(rename = "max_completion_tokens")]
    max_tokens: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    temperature: Option<f32>,
}

#[derive(Debug, Deserialize)]
struct OpenAIVisionApiResponse {
    #[allow(dead_code)]
    id: String,
    model: String,
    choices: Vec<OpenAIVisionChoice>,
    usage: OpenAIVisionUsage,
}

#[derive(Debug, Deserialize)]
struct OpenAIVisionChoice {
    message: OpenAIVisionResponseMessage,
    finish_reason: Option<String>,
}

#[derive(Debug, Deserialize)]
struct OpenAIVisionResponseMessage {
    content: String,
}

#[derive(Debug, Deserialize)]
struct OpenAIVisionUsage {
    prompt_tokens: u32,
    completion_tokens: u32,
    total_tokens: u32,
}

#[derive(Debug, Deserialize)]
struct OpenAIErrorResponse {
    error: OpenAIErrorDetails,
}

#[derive(Debug, Deserialize)]
struct OpenAIErrorDetails {
    message: String,
    #[allow(dead_code)]
    #[serde(rename = "type")]
    error_type: Option<String>,
}

// ── OpenAIAdapter vision helper methods ──────────────────────────────────────

impl OpenAIAdapter {
    /// Check if a model supports vision.
    pub fn is_vision_model(model: &str) -> bool {
        VISION_MODELS.contains(&model)
    }

    fn calculate_backoff_delay(
        retry_attempt: u32,
        initial_backoff_ms: u64,
        backoff_multiplier: f64,
    ) -> u64 {
        let delay = initial_backoff_ms as f64 * backoff_multiplier.powi(retry_attempt as i32);
        delay as u64
    }

    fn is_transient_error(status: StatusCode) -> bool {
        matches!(
            status,
            StatusCode::TOO_MANY_REQUESTS
                | StatusCode::INTERNAL_SERVER_ERROR
                | StatusCode::BAD_GATEWAY
                | StatusCode::SERVICE_UNAVAILABLE
                | StatusCode::GATEWAY_TIMEOUT
        )
    }

    fn map_status_to_error(status: StatusCode, message: String) -> VisionError {
        match status {
            StatusCode::BAD_REQUEST => VisionError::InvalidImage(message),
            StatusCode::UNAUTHORIZED => VisionError::AuthenticationError(message),
            StatusCode::TOO_MANY_REQUESTS => VisionError::RateLimitExceeded(message),
            StatusCode::INTERNAL_SERVER_ERROR
            | StatusCode::BAD_GATEWAY
            | StatusCode::SERVICE_UNAVAILABLE
            | StatusCode::GATEWAY_TIMEOUT => VisionError::ProviderError(message),
            _ => VisionError::ProviderError(format!("HTTP {}: {}", status.as_u16(), message)),
        }
    }

    /// Execute vision API call with retry logic.
    async fn execute_vision_request(
        &self,
        request_body: OpenAIVisionApiRequest,
        vision_config: &VisionConfig,
    ) -> Result<OpenAIVisionApiResponse, VisionError> {
        let max_retries = vision_config.retry.max_retries;
        let mut last_error: Option<VisionError> = None;

        for attempt in 0..=max_retries {
            let response = self
                .client
                .post(format!("{}/chat/completions", self.config.base_url))
                .header("Authorization", format!("Bearer {}", self.config.api_key))
                .header("Content-Type", "application/json")
                .json(&request_body)
                .send()
                .await
                .map_err(|e| VisionError::NetworkError(format!("Request failed: {}", e)))?;

            let status = response.status();

            if status.is_success() {
                let api_response: OpenAIVisionApiResponse = response.json().await.map_err(|e| {
                    VisionError::ProviderError(format!("Failed to parse response: {}", e))
                })?;
                return Ok(api_response);
            }

            let error_text = response
                .text()
                .await
                .unwrap_or_else(|_| "Failed to read error response".to_string());

            let error_message =
                if let Ok(err) = serde_json::from_str::<OpenAIErrorResponse>(&error_text) {
                    err.error.message
                } else {
                    error_text
                };

            let error = Self::map_status_to_error(status, error_message);

            if attempt < max_retries && Self::is_transient_error(status) {
                last_error = Some(error);
                let delay_ms = Self::calculate_backoff_delay(
                    attempt,
                    vision_config.retry.initial_backoff_ms,
                    vision_config.retry.backoff_multiplier,
                );
                tokio::time::sleep(tokio::time::Duration::from_millis(delay_ms)).await;
                continue;
            }

            return Err(error);
        }

        Err(last_error.unwrap_or(VisionError::MaxRetriesExceeded(max_retries)))
    }

    /// Convert [`VisionContent`] to OpenAI format.
    async fn convert_vision_content(
        &self,
        content: &VisionContent,
    ) -> Result<OpenAIContentPart, LlmError> {
        match content {
            VisionContent::ImageUrl { url, detail } => Ok(OpenAIContentPart::ImageUrl {
                image_url: OpenAIImageUrl {
                    url: url.clone(),
                    detail: Self::convert_detail(*detail),
                },
            }),
            VisionContent::ImageBase64 {
                data,
                media_type,
                detail,
            } => {
                let data_url = format!("data:{};base64,{}", media_type, data);
                Ok(OpenAIContentPart::ImageUrl {
                    image_url: OpenAIImageUrl {
                        url: data_url,
                        detail: Self::convert_detail(*detail),
                    },
                })
            }
            VisionContent::ImageFile { path, detail } => {
                let image_data = fs::read(path).await.map_err(|e| {
                    LlmError::ProcessingError(format!("Failed to read image file: {}", e))
                })?;
                let mime_type = Self::detect_mime_type(path)?;
                let base64_data = general_purpose::STANDARD.encode(&image_data);
                let data_url = format!("data:{};base64,{}", mime_type, base64_data);
                Ok(OpenAIContentPart::ImageUrl {
                    image_url: OpenAIImageUrl {
                        url: data_url,
                        detail: Self::convert_detail(*detail),
                    },
                })
            }
        }
    }

    fn convert_detail(detail: ImageDetail) -> Option<String> {
        match detail {
            ImageDetail::Auto => None,
            ImageDetail::Low => Some("low".to_string()),
            ImageDetail::High => Some("high".to_string()),
        }
    }

    fn detect_mime_type(path: &Path) -> Result<String, LlmError> {
        let extension = path
            .extension()
            .and_then(|ext| ext.to_str())
            .ok_or_else(|| LlmError::InvalidPrompt("Image file has no extension".to_string()))?
            .to_lowercase();

        match extension.as_str() {
            "jpg" | "jpeg" => Ok("image/jpeg".to_string()),
            "png" => Ok("image/png".to_string()),
            "gif" => Ok("image/gif".to_string()),
            "webp" => Ok("image/webp".to_string()),
            _ => Err(LlmError::InvalidPrompt(format!(
                "Unsupported image format: {}",
                extension
            ))),
        }
    }

    /// The `detail` string of a Responses `input_image`: always one of `auto`, `low`, `high`.
    ///
    /// Unlike the chat mapping ([`Self::convert_detail`], which omits `Auto`), the Responses
    /// wire is sent the level explicitly (ledger R-06).
    fn responses_detail(detail: ImageDetail) -> &'static str {
        match detail {
            ImageDetail::Auto => "auto",
            ImageDetail::Low => "low",
            ImageDetail::High => "high",
        }
    }

    /// Convert [`VisionContent`] to a Responses `input_image` part.
    async fn responses_image_part(
        content: &VisionContent,
    ) -> Result<ResponsesVisionPart, LlmError> {
        let (image_url, detail) = match content {
            VisionContent::ImageUrl { url, detail } => (url.clone(), *detail),
            VisionContent::ImageBase64 {
                data,
                media_type,
                detail,
            } => (format!("data:{media_type};base64,{data}"), *detail),
            VisionContent::ImageFile { path, detail } => {
                let image_data = fs::read(path).await.map_err(|e| {
                    LlmError::ProcessingError(format!("Failed to read image file: {}", e))
                })?;
                let mime_type = Self::detect_mime_type(path)?;
                let base64_data = general_purpose::STANDARD.encode(&image_data);
                (format!("data:{mime_type};base64,{base64_data}"), *detail)
            }
        };
        Ok(ResponsesVisionPart::InputImage {
            image_url,
            detail: Self::responses_detail(detail),
        })
    }

    /// A vision call on the Responses wire: build the body, send it once through the shared
    /// Responses sender (retrying only a failure proven to precede the send), and settle the
    /// answer through [`responses::finish`], the same function `generate` settles through.
    ///
    /// Parsing, the outcome table, usage reconciliation, the refusal and empty-answer guard with
    /// its bill, and the `paladin.usage_unreconciled` flag therefore apply exactly as on
    /// `generate`; this path has no outcome or usage mapping of its own. No chat allowlist
    /// applies and none of the chat vision retry loop is used.
    ///
    /// `text` is sent as the leading `input_text` part when present; `max_output_tokens` is the
    /// caller's own cap, never a default, and is refused below the wire's minimum.
    ///
    /// # Errors
    ///
    /// [`LlmError::UnsupportedParameter`] for a cap below the minimum; an image conversion error;
    /// whatever [`responses::send_buffered`] and [`responses::finish`] return.
    async fn responses_vision(
        &self,
        request_id: uuid::Uuid,
        model: &str,
        text: Option<&str>,
        images: &[VisionContent],
        max_output_tokens: Option<u32>,
    ) -> Result<LlmResponse, LlmError> {
        if let Some(cap) = max_output_tokens
            && cap < MIN_OUTPUT_TOKENS
        {
            return Err(LlmError::unsupported_parameter(
                "max_output_tokens",
                cap.to_string(),
                OPENAI_PROVIDER,
                model,
                "the Responses wire's minimum output budget is 16 tokens (D-20)",
            ));
        }

        let mut parts = Vec::with_capacity(images.len() + 1);
        if let Some(text) = text.filter(|text| !text.is_empty()) {
            parts.push(ResponsesVisionPart::InputText {
                text: text.to_string(),
            });
        }
        for image in images {
            parts.push(Self::responses_image_part(image).await?);
        }

        let body = ResponsesVisionRequest::new(model, parts, max_output_tokens);
        let raw = responses::send_buffered(self, model, &body).await?;
        // The cap this body carried is the caller's own, so a length-truncated empty answer
        // names it (REASON-09); the vision body sets no reasoning effort.
        let notes = RequestNotes {
            output_cap: max_output_tokens,
            ..RequestNotes::default()
        };
        responses::finish(self, request_id, model, &raw, notes)
    }

    /// Map an [`LlmError`] from the Responses vision path onto the vision port's own error type.
    ///
    /// [`VisionError`] has no field for a bill, so when the error carries one (an empty or
    /// refused answer, a post-send failure) its token counts are named in the message: a billed
    /// call is never reported as if it cost nothing. No request content and no credential is in
    /// the text; the source error was redacted where it was built.
    fn vision_error_from(error: LlmError) -> VisionError {
        let bill = error.billed_usage().map(|billed| {
            format!(
                " (billed {} prompt and {} completion tokens on {})",
                billed.usage.prompt_tokens, billed.usage.completion_tokens, billed.model
            )
        });
        let rendered = format!("{error}{}", bill.unwrap_or_default());
        match error {
            LlmError::AuthenticationError(message) => VisionError::AuthenticationError(message),
            LlmError::RateLimitExceeded { .. } => VisionError::RateLimitExceeded(rendered),
            LlmError::NetworkError(message) => VisionError::NetworkError(message),
            LlmError::InvalidPrompt(message) => VisionError::InvalidImage(message),
            // The typed do-not-re-send signal (WR-06, D-23): never a retryable `ProviderError`.
            LlmError::PostSendFailure { .. } => VisionError::PostSendFailure(rendered),
            _ => VisionError::ProviderError(rendered),
        }
    }

    async fn build_vision_messages(
        &self,
        request: &LlmRequest,
        vision: &VisionRequest,
    ) -> Result<Vec<OpenAIVisionMessage>, LlmError> {
        // The one path that could reach `/chat/completions` for a Responses-wire model without
        // the operator asking for it (D-17 reading of D-11): refuse it by name before any HTTP
        // call. An operator's explicit `wire: chat` resolves to chat here and is not refused.
        if wire_for(&self.config.model_overrides, &request.model) == OpenAiWire::Responses {
            return Err(LlmError::unsupported_parameter(
                "wire",
                "chat",
                OPENAI_PROVIDER,
                &request.model,
                format!(
                    "this model is served over the Responses wire, which the chat vision path \
                     cannot send; vision calls to it go over /responses, or set \
                     llm.openai.models.{}.wire: chat to use the chat endpoint",
                    request.model
                ),
            ));
        }
        if !Self::is_vision_model(&request.model) {
            return Err(LlmError::ModelNotAvailable(format!(
                "Model {} does not support vision. Supported: {}",
                request.model,
                VISION_MODELS.join(", ")
            )));
        }

        let mut content_parts = vec![];

        if !vision.text.is_empty() {
            content_parts.push(OpenAIContentPart::Text {
                text: vision.text.clone(),
            });
        }

        for image in &vision.images {
            let image_part = self.convert_vision_content(image).await?;
            content_parts.push(image_part);
        }

        Ok(vec![OpenAIVisionMessage {
            role: "user".to_string(),
            content: content_parts,
        }])
    }
}

// ── VisionCapableLlm impl ─────────────────────────────────────────────────────

#[async_trait]
impl VisionCapableLlm for OpenAIAdapter {
    async fn generate_with_vision(
        &self,
        request: LlmRequest,
        vision: VisionRequest,
    ) -> Result<LlmResponse, LlmError> {
        // The wire is a per-model decision (Phase 66): a Responses-wire model receives its images
        // over `/responses`, skipping the chat vision allowlist and the chat retry loop.
        if wire_for(&self.config.model_overrides, &request.model) == OpenAiWire::Responses {
            return self
                .responses_vision(
                    request.id,
                    &request.model,
                    Some(&vision.text),
                    &vision.images,
                    request.prompt.entity.data.parameters.max_tokens,
                )
                .await;
        }

        let vision_config = VisionConfig::default();

        let messages = self.build_vision_messages(&request, &vision).await?;

        let request_body = OpenAIVisionApiRequest {
            model: request.model.clone(),
            messages,
            max_tokens: vision_config.openai.max_tokens,
            temperature: request
                .metadata
                .get("temperature")
                .and_then(|v| v.parse::<f32>().ok()),
        };

        let api_response = self
            .execute_vision_request(request_body, &vision_config)
            .await
            .map_err(|e| match e {
                VisionError::InvalidImage(msg) => LlmError::InvalidPrompt(msg),
                VisionError::AuthenticationError(msg) => LlmError::AuthenticationError(msg),
                VisionError::RateLimitExceeded(msg) => {
                    LlmError::ProcessingError(format!("Rate limit exceeded: {}", msg))
                }
                VisionError::NetworkError(msg) => LlmError::NetworkError(msg),
                VisionError::ProviderError(msg) | VisionError::UnsupportedProvider(msg) => {
                    LlmError::ProcessingError(msg)
                }
                VisionError::Timeout(seconds) => LlmError::Timeout(format!("{} seconds", seconds)),
                VisionError::MaxRetriesExceeded(attempts) => LlmError::ProcessingError(format!(
                    "Max retries exceeded: {} attempts",
                    attempts
                )),
                _ => LlmError::ProcessingError(format!("Vision error: {}", e)),
            })?;

        let content = api_response
            .choices
            .first()
            .map(|choice| choice.message.content.clone())
            .ok_or_else(|| LlmError::ProcessingError("No response content".to_string()))?;

        let finish_reason = api_response
            .choices
            .first()
            .and_then(|choice| choice.finish_reason.as_ref())
            .map(|reason| match reason.as_str() {
                "stop" => FinishReason::Stop,
                "length" => FinishReason::Length,
                "content_filter" => FinishReason::ContentFilter,
                _ => FinishReason::Error(reason.clone()),
            })
            .unwrap_or(FinishReason::Stop);

        Ok(LlmResponse {
            id: uuid::Uuid::new_v4(),
            request_id: request.id,
            model: api_response.model,
            content,
            finish_reason,
            usage: TokenUsage::new(
                api_response.usage.prompt_tokens,
                api_response.usage.completion_tokens,
            ),
            cost: None,
            created_at: Utc::now(),
            metadata: Default::default(),
            function_call: None,
            reasoning: None,
        })
    }

    fn supports_vision(&self) -> bool {
        true
    }
}

// ── VisionPort impl ───────────────────────────────────────────────────────────

#[async_trait]
impl VisionPort for OpenAIAdapter {
    async fn analyze_image(
        &self,
        prompt: &str,
        images: Vec<VisionContent>,
        model: &str,
        max_tokens: Option<u32>,
    ) -> Result<VisionResult, VisionError> {
        if wire_for(&self.config.model_overrides, model) == OpenAiWire::Responses {
            if images.is_empty() {
                return Err(VisionError::InvalidRequest(
                    "At least one image must be provided".to_string(),
                ));
            }
            let response = self
                .responses_vision(
                    uuid::Uuid::new_v4(),
                    model,
                    Some(prompt),
                    &images,
                    max_tokens,
                )
                .await
                .map_err(Self::vision_error_from)?;
            return Ok(VisionResult {
                content: response.content,
                model: response.model,
                token_usage: VisionTokenUsage {
                    prompt_tokens: response.usage.prompt_tokens,
                    completion_tokens: response.usage.completion_tokens,
                    total_tokens: response.usage.total_tokens,
                },
                // Carries `paladin.usage_unreconciled` when the vendor total disagreed.
                metadata: response.metadata,
                timestamp: chrono::Utc::now(),
            });
        }

        if !Self::is_vision_model(model) {
            return Err(VisionError::ModelNotSupported(format!(
                "Model {} does not support vision",
                model
            )));
        }

        if images.is_empty() {
            return Err(VisionError::InvalidRequest(
                "At least one image must be provided".to_string(),
            ));
        }

        let mut content_parts = vec![OpenAIContentPart::Text {
            text: prompt.to_string(),
        }];

        for image in images {
            let image_part = self.convert_vision_content(&image).await.map_err(|e| {
                VisionError::InvalidRequest(format!("Failed to convert image: {}", e))
            })?;
            content_parts.push(image_part);
        }

        let vision_message = OpenAIVisionMessage {
            role: "user".to_string(),
            content: content_parts,
        };

        let request = OpenAIVisionApiRequest {
            model: model.to_string(),
            messages: vec![vision_message],
            max_tokens: max_tokens.unwrap_or(1000) as usize,
            temperature: None,
        };

        let vision_config = VisionConfig::default();
        let response = self.execute_vision_request(request, &vision_config).await?;

        let content = response
            .choices
            .first()
            .ok_or_else(|| VisionError::InvalidRequest("No choices in response".to_string()))?
            .message
            .content
            .clone();

        Ok(VisionResult {
            content,
            model: response.model,
            token_usage: VisionTokenUsage {
                prompt_tokens: response.usage.prompt_tokens,
                completion_tokens: response.usage.completion_tokens,
                total_tokens: response.usage.total_tokens,
            },
            metadata: std::collections::HashMap::new(),
            timestamp: chrono::Utc::now(),
        })
    }

    fn is_vision_model(&self, model: &str) -> bool {
        Self::is_vision_model(model)
    }

    fn provider_name(&self) -> &str {
        "openai"
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::openai::OpenAIConfig;
    use paladin_ports::output::llm_port::BilledUsage;

    fn create_test_adapter() -> OpenAIAdapter {
        let config = OpenAIConfig::new(
            "test-key".to_string(),
            crate::openai::adapter::OPENAI_DEFAULT_MODEL.to_string(),
        );
        OpenAIAdapter::new(config).unwrap()
    }

    /// The switch that writes the golden file instead of comparing against it (the same one the
    /// chat golden table in `adapter.rs` uses).
    const BLESS_SWITCH: &str = "UPDATE_OPENAI_CHAT_GOLDEN";

    /// The exact UTF-8 request body one `generate_with_vision` call to `model` puts on
    /// `POST /chat/completions`.
    async fn capture_chat_vision_body(model: &str) -> String {
        use std::sync::{Arc, Mutex};

        let mut server = mockito::Server::new_async().await;
        let slot: Arc<Mutex<Option<String>>> = Arc::new(Mutex::new(None));
        let writer = Arc::clone(&slot);
        server
            .mock("POST", "/chat/completions")
            .with_status(200)
            .with_header("content-type", "application/json")
            .with_body_from_request(move |req| {
                *writer.lock().expect("the capture slot is never poisoned") =
                    Some(req.utf8_lossy_body().unwrap_or_default().into_owned());
                serde_json::json!({
                    "id": "cmpl-vision-golden",
                    "model": "golden",
                    "choices": [{
                        "message": {"role": "assistant", "content": "ok"},
                        "finish_reason": "stop"
                    }],
                    "usage": {"prompt_tokens": 1, "completion_tokens": 1, "total_tokens": 2}
                })
                .to_string()
                .into_bytes()
            })
            .create_async()
            .await;

        let mut config = OpenAIConfig::new(
            "test-key".to_string(),
            crate::openai::adapter::OPENAI_DEFAULT_MODEL.to_string(),
        );
        config.base_url = server.url();
        config.timeout_seconds = 5;
        let adapter = OpenAIAdapter::new(config).expect("the test config builds an adapter");

        let prompt = paladin_core::platform::container::prompt::PromptItem::new(
            paladin_core::platform::container::prompt::PromptType::User(
                paladin_core::platform::container::prompt::UserPrompt {
                    query: "Describe the banner.".to_string(),
                    context: None,
                },
            ),
        )
        .expect("a user prompt must build");
        let vision = VisionRequest::new(
            "Describe the banner.".to_string(),
            vec![VisionContent::ImageUrl {
                url: "https://example.com/banner.png".to_string(),
                detail: ImageDetail::Low,
            }],
        )
        .expect("a valid vision request");

        adapter
            .generate_with_vision(LlmRequest::new(model, prompt), vision)
            .await
            .unwrap_or_else(|error| {
                panic!("{model}: generate_with_vision must succeed: {error:?}")
            });
        let body = slot
            .lock()
            .expect("the capture slot is never poisoned")
            .take();
        body.unwrap_or_else(|| panic!("{model}: the adapter sent no request body"))
    }

    /// RESP-01 on the vision surface: the chat vision request for `gpt-4o` is byte-identical to the
    /// golden file captured before the Responses dispatch was added to this file. Bless switch
    /// `UPDATE_OPENAI_CHAT_GOLDEN=1` is for an unmodified chat vision path only, never to make this
    /// test pass after an edit.
    #[tokio::test]
    async fn chat_vision_request_bytes_match_the_golden_file() {
        let body = capture_chat_vision_body("gpt-4o").await;
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/golden/openai_chat_requests");
        let path = dir.join("vision.gpt-4o.buffered.json");

        if std::env::var(BLESS_SWITCH).is_ok_and(|v| v == "1") {
            std::fs::create_dir_all(&dir).expect("create the golden directory");
            std::fs::write(&path, format!("{body}\n")).expect("write the golden body");
            return;
        }
        let golden = std::fs::read_to_string(&path)
            .unwrap_or_else(|error| panic!("cannot read {}: {error}", path.display()));
        let golden = golden.strip_suffix('\n').unwrap_or(&golden);
        assert_eq!(
            body, golden,
            "the chat vision request body changed (RESP-01: bless switch {BLESS_SWITCH}=1 is \
             allowed only from an unmodified chat vision path)"
        );
    }

    // ── Vision over the Responses wire (plan 66-08, RESP-07, RESP-03) ────────────────────────

    use crate::registry::{ModelOverride, OpenAiWire};
    use crate::usage_reconcile::USAGE_UNRECONCILED_METADATA_KEY;
    use serde_json::{Value, json};
    use std::sync::{Arc, Mutex};

    const PRO: &str = "gpt-5.5-pro";

    fn adapter_with(
        base_url: &str,
        max_retries: u32,
        forced: &[(&str, OpenAiWire)],
    ) -> OpenAIAdapter {
        let mut config = OpenAIConfig::new(
            "test-key".to_string(),
            crate::openai::adapter::OPENAI_DEFAULT_MODEL.to_string(),
        );
        config.base_url = base_url.to_string();
        config.timeout_seconds = 5;
        config.max_retries = max_retries;
        for (id, wire) in forced {
            config.model_overrides.insert(
                (*id).to_string(),
                ModelOverride {
                    wire: Some(*wire),
                    ..ModelOverride::default()
                },
            );
        }
        OpenAIAdapter::new(config).expect("the test config builds an adapter")
    }

    fn llm_request(model: &str, max_tokens: Option<u32>) -> LlmRequest {
        use paladin_core::platform::container::prompt::{PromptItem, PromptType, UserPrompt};
        let mut request = LlmRequest::new(
            model,
            PromptItem::new(PromptType::User(UserPrompt {
                query: "What is shown?".to_string(),
                context: None,
            }))
            .expect("a user prompt must build"),
        );
        request.prompt.entity.data.parameters.max_tokens = max_tokens;
        request
    }

    fn two_images() -> Vec<VisionContent> {
        vec![
            VisionContent::ImageUrl {
                url: "https://example.com/a.png".to_string(),
                detail: ImageDetail::Auto,
            },
            VisionContent::ImageBase64 {
                data: "QUJD".to_string(),
                media_type: "image/png".to_string(),
                detail: ImageDetail::High,
            },
        ]
    }

    fn vision_request() -> VisionRequest {
        VisionRequest::new("What is shown?".to_string(), two_images()).expect("a valid request")
    }

    /// The tracer-shaped completed body, with cache-read and reasoning sub-counts.
    fn completed_body() -> String {
        json!({
            "id": "resp_v1",
            "object": "response",
            "status": "completed",
            "model": "gpt-5.5-pro-2026-04-23",
            "output": [
                {"type": "reasoning", "summary": []},
                {"type": "message", "role": "assistant", "content": [
                    {"type": "output_text", "text": "A banner"}
                ]}
            ],
            "usage": {
                "input_tokens": 81,
                "input_tokens_details": {"cached_tokens": 40},
                "output_tokens": 1035,
                "output_tokens_details": {"reasoning_tokens": 832},
                "total_tokens": 1116
            }
        })
        .to_string()
    }

    type Captured = Arc<Mutex<Vec<String>>>;

    /// A `/responses` mock answering `body` and recording every request body text.
    async fn responses_mock(
        server: &mut mockito::Server,
        status: usize,
        body: String,
        expect: usize,
    ) -> (mockito::Mock, Captured) {
        let captured: Captured = Arc::new(Mutex::new(Vec::new()));
        let writer = Arc::clone(&captured);
        let mock = server
            .mock("POST", "/responses")
            .with_status(status)
            .with_header("content-type", "application/json")
            .with_body_from_request(move |req| {
                writer
                    .lock()
                    .expect("capture lock")
                    .push(req.utf8_lossy_body().unwrap_or_default().into_owned());
                body.clone().into_bytes()
            })
            .expect(expect)
            .create_async()
            .await;
        (mock, captured)
    }

    async fn no_chat_mock(server: &mut mockito::Server) -> mockito::Mock {
        server
            .mock("POST", "/chat/completions")
            .with_status(200)
            .expect(0)
            .create_async()
            .await
    }

    fn only_body(captured: &Captured) -> Value {
        let bodies = captured.lock().expect("capture lock");
        assert_eq!(bodies.len(), 1, "exactly one request: {bodies:?}");
        serde_json::from_str(&bodies[0]).expect("the captured body is JSON")
    }

    fn expected_input() -> Value {
        json!([{
            "role": "user",
            "content": [
                {"type": "input_text", "text": "What is shown?"},
                {"type": "input_image", "image_url": "https://example.com/a.png", "detail": "auto"},
                {"type": "input_image", "image_url": "data:image/png;base64,QUJD", "detail": "high"}
            ]
        }])
    }

    #[tokio::test]
    async fn generate_with_vision_on_a_responses_model_posts_once_to_responses() {
        let mut server = mockito::Server::new_async().await;
        let chat = no_chat_mock(&mut server).await;
        let (responses, captured) = responses_mock(&mut server, 200, completed_body(), 1).await;

        let adapter = adapter_with(&server.url(), 3, &[]);
        let response = adapter
            .generate_with_vision(llm_request(PRO, None), vision_request())
            .await
            .expect("a pro vision call succeeds");

        // The whole body: no `max_output_tokens` (the request set none), `store: false`, every
        // image carrying `detail`, and nothing else.
        assert_eq!(
            only_body(&captured),
            json!({"model": PRO, "input": expected_input(), "store": false})
        );
        assert_eq!(response.content, "A banner");
        assert_eq!(response.model, "gpt-5.5-pro-2026-04-23");
        assert_eq!(response.usage.prompt_tokens, 81);
        assert_eq!(response.usage.completion_tokens, 1035);
        assert_eq!(response.usage.total_tokens, 1116);
        assert_eq!(response.usage.cache_read_tokens, Some(40));
        assert_eq!(response.usage.reasoning_tokens, Some(832));

        responses.assert_async().await;
        chat.assert_async().await;
    }

    #[tokio::test]
    async fn a_request_max_tokens_becomes_max_output_tokens_on_the_responses_vision_body() {
        let mut server = mockito::Server::new_async().await;
        let (responses, captured) = responses_mock(&mut server, 200, completed_body(), 1).await;

        let adapter = adapter_with(&server.url(), 0, &[]);
        adapter
            .generate_with_vision(llm_request(PRO, Some(256)), vision_request())
            .await
            .expect("a pro vision call succeeds");

        assert_eq!(only_body(&captured)["max_output_tokens"], 256);
        responses.assert_async().await;
    }

    #[tokio::test]
    async fn a_cap_below_the_responses_minimum_is_refused_before_any_request() {
        let mut server = mockito::Server::new_async().await;
        let (responses, _captured) = responses_mock(&mut server, 200, completed_body(), 0).await;

        let adapter = adapter_with(&server.url(), 0, &[]);
        let error = adapter
            .generate_with_vision(llm_request(PRO, Some(8)), vision_request())
            .await
            .expect_err("a cap of 8 is below the wire's minimum");
        assert!(
            matches!(
                error,
                LlmError::UnsupportedParameter { ref param, .. } if param == "max_output_tokens"
            ),
            "{error:?}"
        );
        responses.assert_async().await;
    }

    #[tokio::test]
    async fn analyze_image_on_a_responses_model_posts_once_to_responses() {
        let mut server = mockito::Server::new_async().await;
        let chat = no_chat_mock(&mut server).await;
        let (responses, captured) = responses_mock(&mut server, 200, completed_body(), 2).await;

        let adapter = adapter_with(&server.url(), 3, &[]);
        let result = adapter
            .analyze_image("What is shown?", two_images(), PRO, None)
            .await
            .expect("a pro analyze_image call succeeds");

        assert_eq!(result.content, "A banner");
        assert_eq!(result.model, "gpt-5.5-pro-2026-04-23");
        assert_eq!(result.token_usage.prompt_tokens, 81);
        assert_eq!(result.token_usage.completion_tokens, 1035);
        assert_eq!(result.token_usage.total_tokens, 1116);
        assert_eq!(
            serde_json::from_str::<Value>(&captured.lock().unwrap()[0]).unwrap(),
            json!({"model": PRO, "input": expected_input(), "store": false})
        );

        // The caller's own cap rides as `max_output_tokens`.
        adapter
            .analyze_image("What is shown?", two_images(), PRO, Some(300))
            .await
            .expect("a capped call succeeds");
        let second: Value = serde_json::from_str(&captured.lock().unwrap()[1]).unwrap();
        assert_eq!(second["max_output_tokens"], 300);
        assert_eq!(second["store"], false);

        responses.assert_async().await;
        chat.assert_async().await;
    }

    /// A model the operator forces onto the Responses wire skips the chat vision allowlist.
    #[tokio::test]
    async fn a_model_forced_onto_responses_skips_the_chat_vision_allowlist() {
        let mut server = mockito::Server::new_async().await;
        let chat = no_chat_mock(&mut server).await;
        let (responses, _captured) = responses_mock(&mut server, 200, completed_body(), 1).await;

        // `gpt-4o` is on the chat allowlist; `custom-vision-id` is on neither list.
        let adapter = adapter_with(
            &server.url(),
            0,
            &[("custom-vision-id", OpenAiWire::Responses)],
        );
        adapter
            .generate_with_vision(llm_request("custom-vision-id", None), vision_request())
            .await
            .expect("the override sends it to /responses");
        responses.assert_async().await;
        chat.assert_async().await;
    }

    #[tokio::test]
    async fn a_responses_vision_answer_with_no_text_is_a_billed_empty_completion() {
        let body = json!({
            "status": "completed",
            "model": "gpt-5.5-pro-2026-04-23",
            "output": [{"type": "reasoning", "summary": []}],
            "usage": {"input_tokens": 10, "output_tokens": 64, "total_tokens": 74}
        })
        .to_string();
        let mut server = mockito::Server::new_async().await;
        let (responses, _captured) = responses_mock(&mut server, 200, body, 1).await;

        let adapter = adapter_with(&server.url(), 3, &[]);
        let error = adapter
            .generate_with_vision(llm_request(PRO, None), vision_request())
            .await
            .expect_err("an empty vision answer is never Ok");
        assert!(
            matches!(error, LlmError::EmptyCompletion { .. }),
            "{error:?}"
        );
        let billed = error.billed_usage().expect("the bill rides on the error");
        assert_eq!(billed.model, "gpt-5.5-pro-2026-04-23");
        assert_eq!(billed.usage.prompt_tokens, 10);
        assert_eq!(billed.usage.completion_tokens, 64);
        assert_eq!(billed.usage.total_tokens, 74);
        responses.assert_async().await;
    }

    #[tokio::test]
    async fn a_responses_vision_answer_with_a_disagreeing_total_is_flagged() {
        let body = json!({
            "status": "completed",
            "model": "gpt-5.5-pro-2026-04-23",
            "output": [{"type": "message", "role": "assistant", "content": [
                {"type": "output_text", "text": "A banner"}
            ]}],
            "usage": {"input_tokens": 10, "output_tokens": 64, "total_tokens": 9999}
        })
        .to_string();
        let mut server = mockito::Server::new_async().await;
        let (responses, _captured) = responses_mock(&mut server, 200, body, 1).await;

        let adapter = adapter_with(&server.url(), 0, &[]);
        let response = adapter
            .generate_with_vision(llm_request(PRO, None), vision_request())
            .await
            .expect("a disagreeing total is flagged, not refused");
        assert_eq!(response.usage.total_tokens, 74, "the mapped total stands");
        assert_eq!(
            response.metadata[USAGE_UNRECONCILED_METADATA_KEY],
            "total:vendor=9999,mapped=74"
        );
        responses.assert_async().await;
    }

    #[tokio::test]
    async fn a_responses_vision_503_is_a_post_send_failure_after_one_request() {
        let mut server = mockito::Server::new_async().await;
        let chat = no_chat_mock(&mut server).await;
        let (responses, _captured) = responses_mock(
            &mut server,
            503,
            r#"{"error":{"message":"overloaded"}}"#.to_string(),
            1,
        )
        .await;

        let adapter = adapter_with(&server.url(), 3, &[]);
        let error = adapter
            .generate_with_vision(llm_request(PRO, None), vision_request())
            .await
            .expect_err("a 503 is a failure");
        assert!(
            matches!(error, LlmError::PostSendFailure { .. }),
            "{error:?}"
        );
        responses.assert_async().await;
        chat.assert_async().await;
    }

    /// Plan 66-22 (WR-06, D-23), Task 1: pins the vision surface's mapping of a post-send failure
    /// as it is today. `VisionPort::analyze_image` on a pro model answered with a 503 sends ONE
    /// request despite `max_retries: 3`, and the failure reaches the caller as
    /// `VisionError::ProviderError` (there is no typed post-send variant) whose text still says
    /// the call "was not re-sent". The owner's Task 2 choice changes this expectation.
    #[tokio::test]
    async fn a_responses_vision_post_send_failure_maps_to_one_request() {
        let mut server = mockito::Server::new_async().await;
        let (responses, _captured) = responses_mock(
            &mut server,
            503,
            r#"{"error":{"message":"overloaded"}}"#.to_string(),
            1,
        )
        .await;

        let adapter = adapter_with(&server.url(), 3, &[]);
        let error = adapter
            .analyze_image("What is shown?", two_images(), PRO, None)
            .await
            .expect_err("a 503 is a failure");
        let rendered = error.to_string();
        assert!(
            matches!(error, VisionError::PostSendFailure(_)),
            "a possibly-billed failure is never a retryable ProviderError: {rendered}"
        );
        assert!(rendered.contains("was not re-sent"), "{rendered}");
        responses.assert_async().await;
    }

    /// Plan 66-22 (WR-06, D-23): a post-send failure that carries a bill keeps the bill in the
    /// text of the typed `VisionError::PostSendFailure`, so a billed call is never reported as if
    /// it cost nothing.
    #[test]
    fn a_billed_post_send_failure_keeps_its_bill_in_the_typed_vision_error() {
        let source = LlmError::post_send_failure(OPENAI_PROVIDER, PRO, "body ended early")
            .with_billed_usage(BilledUsage::new(PRO, TokenUsage::new(10, 64)));
        let error = OpenAIAdapter::vision_error_from(source);
        let rendered = error.to_string();
        assert!(
            matches!(error, VisionError::PostSendFailure(_)),
            "{rendered}"
        );
        assert!(
            rendered.contains("10 prompt") && rendered.contains("64 completion"),
            "the bill is named: {rendered}"
        );
        assert!(rendered.contains("was not re-sent"), "{rendered}");
    }

    /// A 429 still maps to `RateLimitExceeded` and a refused connection to `NetworkError`: only a
    /// post-send failure gets the typed do-not-re-send variant.
    #[test]
    fn rate_limit_and_network_errors_keep_their_vision_classes() {
        let limited = OpenAIAdapter::vision_error_from(LlmError::rate_limited(None));
        assert!(
            matches!(limited, VisionError::RateLimitExceeded(_)),
            "{limited}"
        );
        let network =
            OpenAIAdapter::vision_error_from(LlmError::NetworkError("refused".to_string()));
        assert!(matches!(network, VisionError::NetworkError(_)), "{network}");
    }

    #[tokio::test]
    async fn analyze_image_maps_a_responses_failure_to_a_vision_error_with_its_bill() {
        let body = json!({
            "status": "completed",
            "model": "gpt-5.5-pro-2026-04-23",
            "output": [{"type": "reasoning", "summary": []}],
            "usage": {"input_tokens": 10, "output_tokens": 64, "total_tokens": 74}
        })
        .to_string();
        let mut server = mockito::Server::new_async().await;
        let (responses, _captured) = responses_mock(&mut server, 200, body, 1).await;

        let adapter = adapter_with(&server.url(), 0, &[]);
        let error = adapter
            .analyze_image("What is shown?", two_images(), PRO, None)
            .await
            .expect_err("an empty answer is never Ok");
        let rendered = error.to_string();
        assert!(matches!(error, VisionError::ProviderError(_)), "{rendered}");
        assert!(
            rendered.contains("10 prompt") && rendered.contains("64 completion"),
            "the bill is named: {rendered}"
        );
        responses.assert_async().await;
    }

    /// The chat vision builder refuses a Responses-wire model before any request: the one path
    /// that could reach chat without the operator asking for it (D-17 reading of D-11).
    #[tokio::test]
    async fn the_chat_vision_builder_refuses_a_responses_wire_model_before_any_request() {
        let mut server = mockito::Server::new_async().await;
        let chat = no_chat_mock(&mut server).await;
        let (responses, _captured) = responses_mock(&mut server, 200, completed_body(), 0).await;

        let adapter = adapter_with(&server.url(), 0, &[]);
        let error = adapter
            .build_vision_messages(&llm_request(PRO, None), &vision_request())
            .await
            .expect_err("the chat builder must refuse a Responses-wire model");
        assert!(
            matches!(
                error,
                LlmError::UnsupportedParameter { ref param, ref value, ref model, .. }
                    if param == "wire" && value == "chat" && model == PRO
            ),
            "{error:?}"
        );
        chat.assert_async().await;
        responses.assert_async().await;
    }

    /// An operator who forces `wire: chat` on a model the chat allowlist does not list gets the
    /// chat path's own, unchanged allowlist refusal: the escape hatch is not widened here.
    #[tokio::test]
    async fn a_forced_chat_wire_keeps_the_chat_allowlist_refusal() {
        let adapter = adapter_with("http://127.0.0.1:1", 0, &[(PRO, OpenAiWire::Chat)]);
        let error = adapter
            .generate_with_vision(llm_request(PRO, None), vision_request())
            .await
            .expect_err("the chat allowlist does not list the pro id");
        assert!(matches!(error, LlmError::ModelNotAvailable(_)), "{error:?}");
    }

    #[test]
    fn vision_request_carries_max_completion_tokens() {
        let request = OpenAIVisionApiRequest {
            model: "gpt-4o-mini".to_string(),
            messages: Vec::new(),
            max_tokens: 1000,
            temperature: None,
        };
        let body = serde_json::to_value(&request).unwrap();
        assert_eq!(body["max_completion_tokens"], 1000, "{body}");
        assert!(body.get("max_tokens").is_none(), "{body}");
    }

    #[test]
    fn test_is_vision_model() {
        assert!(OpenAIAdapter::is_vision_model("gpt-4o"));
        assert!(OpenAIAdapter::is_vision_model("gpt-4o-mini"));
        assert!(OpenAIAdapter::is_vision_model("gpt-4-vision-preview"));
        assert!(OpenAIAdapter::is_vision_model("gpt-4-turbo"));
        assert!(!OpenAIAdapter::is_vision_model("gpt-3.5-turbo"));
    }

    #[test]
    fn test_convert_detail() {
        assert_eq!(OpenAIAdapter::convert_detail(ImageDetail::Auto), None);
        assert_eq!(
            OpenAIAdapter::convert_detail(ImageDetail::Low),
            Some("low".to_string())
        );
        assert_eq!(
            OpenAIAdapter::convert_detail(ImageDetail::High),
            Some("high".to_string())
        );
    }

    /// Phase 66 D-21: a Responses-wire vision call dropped by a caller's timeout while the server
    /// holds is a cut send. The one arming site is `responses::open_once`, reached through the
    /// shared sender, so nothing in this file arms anything.
    #[tokio::test]
    async fn analyze_image_dropped_by_a_timeout_on_a_responses_model_leaves_one_cut_send() {
        use crate::openai::responses::test_server;
        use paladin_ports::output::spend_scope::{ATTEMPT_SPEND, SpendScope};
        use std::time::Duration;

        let server = test_server::start(test_server::Reply::Silent(Duration::from_secs(5))).await;
        let adapter = adapter_with(&server.url(), 3, &[]);
        let scope = SpendScope::new();

        ATTEMPT_SPEND
            .scope(scope.clone(), async {
                let outcome = tokio::time::timeout(
                    Duration::from_secs(1),
                    adapter.analyze_image("What is shown?", two_images(), PRO, None),
                )
                .await;
                assert!(outcome.is_err(), "the caller's timeout dropped the call");
            })
            .await;

        assert_eq!(scope.sends_cut_in_flight(), 1);
        assert_eq!(server.arrivals(), 1, "and it was sent exactly once");
    }

    #[test]
    fn test_vision_config_default() {
        let adapter = create_test_adapter();
        assert!(adapter.supports_vision());
        assert_eq!(adapter.provider_name(), "openai");
    }

    #[test]
    fn test_vision_retry_config_default() {
        let config = VisionRetryConfig::default();
        assert_eq!(config.max_retries, 3);
        assert_eq!(config.initial_backoff_ms, 1000);
        assert_eq!(config.backoff_multiplier, 2.0);
    }
}

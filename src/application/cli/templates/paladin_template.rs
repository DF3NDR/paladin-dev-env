//! Paladin configuration template generator

/// Stand-in for the Anthropic adapter's default model in builds without `llm-anthropic`.
///
/// `anthropic_model_is_the_adapters_default` pins it equal to `ANTHROPIC_DEFAULT_MODEL`.
#[cfg_attr(feature = "llm-anthropic", allow(dead_code))]
const ANTHROPIC_MODEL_MIRROR: &str = "claude-haiku-5-5";

/// The model a generated Anthropic file names: the Anthropic adapter's default.
fn anthropic_model() -> &'static str {
    #[cfg(feature = "llm-anthropic")]
    {
        paladin_llm::anthropic::adapter::ANTHROPIC_DEFAULT_MODEL
    }
    #[cfg(not(feature = "llm-anthropic"))]
    {
        ANTHROPIC_MODEL_MIRROR
    }
}

/// The `model` a generated Paladin file names for `provider`.
pub(crate) fn default_model(provider: &str) -> &'static str {
    match provider {
        "deepseek" => "deepseek-chat",
        "anthropic" => anthropic_model(),
        _ => "gpt-4o-mini",
    }
}

/// The `temperature` line a generated Paladin file holds for `provider`, with the comment it
/// needs.
///
/// The Anthropic default model takes `1.0` only (`registry/seeded.rs`), and `agent run` refuses
/// a file that writes another value. The line says so in the file itself.
pub(crate) fn temperature_setting(provider: &str) -> &'static str {
    match provider {
        "anthropic" => {
            "# Anthropic: keep 1.0. The model above takes no other temperature, and `agent run`\n\
             # refuses the file with another value.\n\
             temperature: 1.0"
        }
        _ => "temperature: 0.7",
    }
}

/// Whether `c` would end a line of the file, or may not be written in a YAML file as it is.
///
/// DEL and the C1 controls are among them; `agent new` refuses a name that holds one.
fn needs_escape(c: char) -> bool {
    c.is_control() || matches!(c, '\u{2028}' | '\u{2029}' | '\u{fffe}' | '\u{ffff}')
}

/// `name` as a double-quoted YAML scalar that loads as `name`.
fn quoted_name(name: &str) -> String {
    // A JSON string is such a scalar, but for the characters JSON leaves as they are.
    let json = serde_json::Value::from(name).to_string();
    let mut quoted = String::with_capacity(json.len());
    for c in json.chars() {
        if needs_escape(c) {
            quoted.push_str(&format!("\\u{:04x}", u32::from(c)));
        } else {
            quoted.push(c);
        }
    }
    quoted
}

/// `name` for the header comment and the prompt, where nothing can be escaped: a tab stays, and
/// any other character that [`needs_escape`] becomes a space.
fn name_on_one_line(name: &str) -> String {
    name.chars()
        .map(|c| if needs_escape(c) && c != '\t' { ' ' } else { c })
        .collect()
}

/// Generate a Paladin YAML configuration template
///
/// # Arguments
/// * `name` - Name for the Paladin
/// * `provider` - LLM provider (openai, deepseek, or anthropic)
///
/// # Returns
/// A formatted YAML template string with all configuration options documented
pub fn generate_paladin_template(name: &str, provider: &str) -> String {
    format!(
        r#"# Paladin Configuration Template
# Generated for: {name}

# Required: Name of the Paladin
name: {quoted_name}

# Required: System prompt defining the Paladin's behavior and personality
# This is the core instruction that shapes how the Paladin responds
system_prompt: |
  You are a helpful AI assistant named {name}.
  Your goal is to provide accurate, helpful, and thoughtful responses.
  Always be clear, concise, and considerate in your communication.

# Required: Model to use for generation
# Examples: "gpt-4o-mini", "gpt-5.4-mini", "deepseek-chat", "{anthropic_example}"
model: "{default_model}"

# Optional: Temperature for response generation (0.0 - 2.0)
# Lower values (0.0-0.7) = more focused and deterministic
# Higher values (0.7-2.0) = more creative and random
# Default: 0.7
{temperature_setting}

# Optional: Maximum number of reasoning loops
# The Paladin will iterate up to this many times to refine its response
# Default: 3
max_loops: 3

# Optional: Timeout in seconds for the entire execution
# Default: 300 (5 minutes)
timeout_seconds: 300

# Optional: Stop words that trigger early termination
# If any of these strings appear in the output, execution stops
# Default: []
stop_words: []
  # - "DONE"
  # - "FINISHED"

# Required: LLM Provider Configuration
provider:
  # Provider type: openai, deepseek, or anthropic
  type: {provider}
  # Note: API key is loaded from environment variable:
  # - OPENAI_API_KEY for openai
  # - DEEPSEEK_API_KEY for deepseek
  # - ANTHROPIC_API_KEY for anthropic

# Optional: Garrison (Memory) Configuration
# Uncomment to enable conversation history and context retention
# garrison:
#   # Type: in_memory (fast, ephemeral) or sqlite (persistent)
#   type: in_memory
#   config:
#     # For in_memory: maximum number of entries to retain
#     max_entries: 100
#     
#     # For sqlite: path to database file
#     # path: "./garrison.db"

# Optional: Arsenal (Tools/MCP) Configuration
# Uncomment to enable external tool access via Model Context Protocol
# arsenal:
#   mcp_servers:
#     # STDIO-based MCP server (runs as subprocess)
#     - name: web_search
#       type: stdio
#       command: uvx
#       args:
#         - mcp-web-search
#     
#     # SSE-based MCP server (connects to HTTP endpoint)
#     # - name: api_service
#     #   type: sse
#     #   endpoint: http://localhost:3000/mcp

# Optional: Autonomous Features Configuration
# Uncomment to enable planning, prompt generation, dynamic temperature
# adjustment, or agent handoffs. Note: the --auto-plan / --auto-prompt /
# --dynamic-temp / --enable-handoffs CLI flags force their feature on over
# this section but cannot turn one off.
# autonomous:
#   planning:
#     enabled: false        # default: false
#     max_subtasks: 10      # default: 10
#   prompt_generation:
#     enabled: false        # default: false
#     description: null     # default: null (required if enabled)
#   dynamic_temperature:
#     enabled: false        # default: false
#     min: 0.1               # default: 0.1
#     max: 0.9               # default: 0.9
#   handoffs:
#     enabled: false        # default: false
#     strategy: Automatic   # default: Automatic (Explicit, Threshold also available)
#     max_depth: 5          # default: 5
#     retry:
#       max_retries: 3            # default: 3
#       initial_backoff_ms: 1000  # default: 1000
#       backoff_multiplier: 2.0   # default: 2.0
"#,
        name = name_on_one_line(name),
        quoted_name = quoted_name(name),
        provider = provider,
        default_model = default_model(provider),
        anthropic_example = anthropic_model(),
        temperature_setting = temperature_setting(provider),
    )
}

/// What a generated Anthropic Paladin file must satisfy to run, shared with the onboarding
/// wizard's tests. No request is sent.
#[cfg(all(test, feature = "llm-anthropic"))]
pub(crate) mod anthropic_sample {
    use crate::application::cli::config::load_paladin_config;
    use crate::application::services::paladin::paladin_builder::PaladinBuilder;
    use paladin_llm::anthropic::{AnthropicAdapter, AnthropicConfig};
    use paladin_ports::output::llm_port::LlmPort;
    use std::sync::Arc;

    /// The real adapter, with a key that is not one.
    pub(crate) fn adapter() -> Arc<dyn LlmPort> {
        let config = AnthropicConfig::new(
            "test-key-not-a-secret".to_string(),
            paladin_llm::anthropic::adapter::ANTHROPIC_DEFAULT_MODEL.to_string(),
        );
        Arc::new(AnthropicAdapter::new(config).expect("adapter"))
    }

    /// Whether the Anthropic registry has a seeded row for `model`: every seeded row states a
    /// maximum output, and the fallback profile of an unlisted model states none.
    pub(crate) fn is_seeded(model: &str) -> bool {
        adapter()
            .model_profile(model)
            .is_some_and(|profile| profile.max_output_tokens.is_some())
    }

    /// Fails unless `yaml` loads as `agent run` loads it, names a model the registry has a
    /// row for, and builds with the values `agent run` hands the builder.
    pub(crate) async fn assert_runnable(yaml: &str) {
        let dir = tempfile::TempDir::new().expect("temp dir");
        let path = dir.path().join("paladin.yaml");
        std::fs::write(&path, yaml).expect("write sample");
        let config = load_paladin_config(&path).expect("sample loads");

        assert_eq!(config.provider.provider_type, "anthropic");
        assert!(
            is_seeded(&config.model),
            "no seeded Anthropic registry row for '{}'",
            config.model
        );

        let mut builder = PaladinBuilder::new(adapter())
            .system_prompt(&config.system_prompt)
            .name(&config.name)
            .model(&config.model)
            .temperature(config.temperature)
            .max_loops(config.max_loops.as_u32())
            .timeout_seconds(config.timeout_seconds);
        for word in &config.stop_words {
            builder = builder.add_stop_word(word);
        }
        if let Err(error) = builder.build().await {
            panic!("`agent run` would refuse the generated file: {error}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generate_template_openai() {
        let template = generate_paladin_template("test-agent", "openai");
        assert!(template.contains("name: \"test-agent\""));
        assert!(template.contains("type: openai"));
        assert!(template.contains("model: \"gpt-4o-mini\""));
        assert!(template.contains("system_prompt"));
    }

    #[test]
    fn test_generate_template_deepseek() {
        let template = generate_paladin_template("analyzer", "deepseek");
        assert!(template.contains("name: \"analyzer\""));
        assert!(template.contains("type: deepseek"));
        assert!(template.contains("model: \"deepseek-chat\""));
    }

    #[test]
    fn test_generate_template_anthropic() {
        let template = generate_paladin_template("assistant", "anthropic");
        assert!(template.contains("name: \"assistant\""));
        assert!(template.contains("type: anthropic"));
    }

    /// A retirement is caught by the registry: the generated model has to have a row in it,
    /// and the generated values have to pass the builder `agent run` uses.
    #[cfg(feature = "llm-anthropic")]
    #[tokio::test]
    async fn generated_anthropic_template_is_runnable() {
        super::anthropic_sample::assert_runnable(&generate_paladin_template(
            "assistant",
            "anthropic",
        ))
        .await;
    }

    /// The control for the row check above: a retired id has no row.
    #[cfg(feature = "llm-anthropic")]
    #[test]
    fn the_registry_has_no_row_for_a_retired_anthropic_id() {
        assert!(!super::anthropic_sample::is_seeded(
            "claude-3-5-sonnet-20241022"
        ));
    }

    #[cfg(feature = "llm-anthropic")]
    #[test]
    fn anthropic_model_is_the_adapters_default() {
        let expected = paladin_llm::anthropic::adapter::ANTHROPIC_DEFAULT_MODEL;
        assert_eq!(default_model("anthropic"), expected);
        assert_eq!(ANTHROPIC_MODEL_MIRROR, expected);
    }

    #[test]
    fn test_template_is_valid_yaml() {
        let template = generate_paladin_template("test", "openai");
        // Verify it parses as valid YAML
        let result = serde_yaml::from_str::<serde_yaml::Value>(&template);
        assert!(result.is_ok(), "Generated template should be valid YAML");
    }

    #[test]
    fn test_generate_template_documents_autonomous_section() {
        // The generated template documents the `autonomous:` section and
        // all four sub-sections, matching `PaladinYamlConfig.autonomous`'s
        // schema key-for-key (D-06's `AutonomousConfig` reuse). Resolves
        // 06-CONTEXT.md's open discretion question in favour of emitting
        // the example.
        let template = generate_paladin_template("test-agent", "openai");
        assert!(template.contains("autonomous:"));
        assert!(template.contains("planning"));
        assert!(template.contains("prompt_generation"));
        assert!(template.contains("dynamic_temperature"));
        assert!(template.contains("handoffs"));
    }

    #[test]
    fn test_generate_template_autonomous_section_is_commented_out() {
        // Every line mentioning `autonomous:` or one of its four
        // sub-sections is a `#` comment -- required for
        // `test_template_is_valid_yaml` to keep passing once this section
        // exists, and for the section to be inert until an operator
        // deliberately uncomments it.
        let template = generate_paladin_template("test-agent", "openai");
        let markers = [
            "autonomous:",
            "planning",
            "prompt_generation",
            "dynamic_temperature",
            "handoffs",
        ];

        for line in template.lines() {
            if markers.iter().any(|marker| line.contains(marker)) {
                let trimmed = line.trim_start();
                assert!(
                    trimmed.starts_with('#'),
                    "expected autonomous-section line to be commented out: {line:?}"
                );
            }
        }
    }
}

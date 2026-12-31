//! Battalion YAML configuration types for multi-agent orchestration
//!
//! This module defines the configuration schema for each Battalion orchestration pattern:
//! - **Formation**: Sequential execution (output N → input N+1)
//! - **Phalanx**: Concurrent execution with result aggregation
//! - **Campaign**: Graph/DAG-based conditional routing
//! - **Chain of Command**: Hierarchical delegation with commander
//! - **Conclave**: Experts in parallel, synthesised by an aggregator
//! - **Maneuver**: Flow DSL-based orchestration
//!
//! A Paladin entry takes one of the forms described on [`PaladinReference`].
//!
//! # Example Formation Config
//!
//! ```rust
//! # fn main() -> Result<(), Box<dyn std::error::Error>> {
//! use std::io::Write;
//!
//! use paladin::application::cli::config::loader::load_battalion_config;
//!
//! let yaml = r#"
//! type: formation
//! name: "document-pipeline"
//! paladins:
//!   - name: "analyzer"
//!     system_prompt: "Analyze the input"
//!     model: "gpt-4o-mini"
//!     provider:
//!       type: "openai"
//!   - name: "summarizer"
//!     system_prompt: "Summarize the analysis"
//!     model: "gpt-4o-mini"
//!     provider:
//!       type: "openai"
//! "#;
//!
//! let mut file = tempfile::NamedTempFile::new()?;
//! file.write_all(yaml.as_bytes())?;
//!
//! let config = load_battalion_config(file.path())?;
//! assert_eq!(config.battalion_type(), "formation");
//! # Ok(())
//! # }
//! ```

use crate::application::cli::config::paladin_config::PaladinYamlConfig;
use crate::application::cli::error::CliError;
use serde::{Deserialize, Serialize};

/// Battalion YAML configuration with type discriminator
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum BattalionYamlConfig {
    #[serde(rename = "formation")]
    Formation(FormationConfig),

    #[serde(rename = "phalanx")]
    Phalanx(PhalanxConfig),

    #[serde(rename = "campaign")]
    Campaign(CampaignConfig),

    #[serde(rename = "chain-of-command", alias = "chain_of_command")]
    ChainOfCommand(ChainOfCommandConfig),

    #[serde(rename = "conclave")]
    Conclave(ConclaveConfig),

    #[serde(rename = "maneuver")]
    Maneuver(ManeuverConfig),
}

impl BattalionYamlConfig {
    /// Get the battalion type as a string
    pub fn battalion_type(&self) -> &str {
        match self {
            BattalionYamlConfig::Formation(_) => "formation",
            BattalionYamlConfig::Phalanx(_) => "phalanx",
            BattalionYamlConfig::Campaign(_) => "campaign",
            BattalionYamlConfig::ChainOfCommand(_) => "chain-of-command",
            BattalionYamlConfig::Conclave(_) => "conclave",
            BattalionYamlConfig::Maneuver(_) => "maneuver",
        }
    }

    /// Validate the battalion configuration
    pub fn validate(&self) -> Result<(), CliError> {
        match self {
            BattalionYamlConfig::Formation(config) => config.validate(),
            BattalionYamlConfig::Phalanx(config) => config.validate(),
            BattalionYamlConfig::Campaign(config) => config.validate(),
            BattalionYamlConfig::ChainOfCommand(config) => config.validate(),
            BattalionYamlConfig::Conclave(config) => config.validate(),
            BattalionYamlConfig::Maneuver(config) => config.validate(),
        }
    }
}

/// Formation configuration - Sequential execution
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FormationConfig {
    /// Name of the formation
    pub name: String,

    /// List of Paladins in execution order
    pub paladins: Vec<PaladinReference>,

    /// Whether to pass output from one Paladin to the next
    #[serde(default = "default_true")]
    pub pass_output_to_next: bool,
}

impl FormationConfig {
    fn validate(&self) -> Result<(), CliError> {
        if self.name.is_empty() {
            return Err(CliError::MissingRequiredField {
                field: "name".to_string(),
                message: "Campaign name is required".to_string(),
            });
        }

        if self.paladins.is_empty() {
            return Err(CliError::ValidationError {
                message: "Formation must have at least one Paladin".to_string(),
            });
        }

        Ok(())
    }
}

/// Phalanx configuration - Parallel execution
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PhalanxConfig {
    /// Name of the phalanx
    pub name: String,

    /// List of Paladins to execute in parallel
    pub paladins: Vec<PaladinReference>,

    /// Optional inputs for each Paladin (if different)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inputs: Option<Vec<String>>,
}

impl PhalanxConfig {
    fn validate(&self) -> Result<(), CliError> {
        if self.name.is_empty() {
            return Err(CliError::MissingRequiredField {
                field: "name".to_string(),
                message: "Phalanx name is required".to_string(),
            });
        }

        if self.paladins.is_empty() {
            return Err(CliError::ValidationError {
                message: "Phalanx must have at least one Paladin".to_string(),
            });
        }

        // If inputs provided, must match paladin count
        if let Some(inputs) = &self.inputs
            && inputs.len() != self.paladins.len()
        {
            return Err(CliError::ValidationError {
                message: format!(
                    "Number of inputs ({}) must match number of Paladins ({})",
                    inputs.len(),
                    self.paladins.len()
                ),
            });
        }

        Ok(())
    }
}

/// Campaign configuration - DAG-based execution
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CampaignConfig {
    /// Name of the campaign
    pub name: String,

    /// Nodes in the DAG (Paladins)
    pub nodes: Vec<CampaignNode>,

    /// Edges defining dependencies
    pub edges: Vec<CampaignEdge>,

    /// Starting node ID
    pub start_node: String,
}

impl CampaignConfig {
    fn validate(&self) -> Result<(), CliError> {
        if self.name.is_empty() {
            return Err(CliError::MissingRequiredField {
                field: "name".to_string(),
                message: "Campaign name is required".to_string(),
            });
        }

        if self.nodes.is_empty() {
            return Err(CliError::ValidationError {
                message: "Campaign must have at least one node".to_string(),
            });
        }

        // Validate start_node exists
        if !self.nodes.iter().any(|n| n.id == self.start_node) {
            return Err(CliError::ValidationError {
                message: format!("Start node '{}' not found in nodes", self.start_node),
            });
        }

        // Validate all edge references exist
        for edge in &self.edges {
            if !self.nodes.iter().any(|n| n.id == edge.from) {
                return Err(CliError::ValidationError {
                    message: format!("Edge references non-existent node: {}", edge.from),
                });
            }
            if !self.nodes.iter().any(|n| n.id == edge.to) {
                return Err(CliError::ValidationError {
                    message: format!("Edge references non-existent node: {}", edge.to),
                });
            }
        }

        Ok(())
    }
}

/// Campaign node (Paladin in DAG)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CampaignNode {
    /// Unique node ID
    pub id: String,

    /// Paladin reference
    pub paladin: PaladinReference,
}

/// Campaign edge (dependency between nodes)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CampaignEdge {
    /// Source node ID
    pub from: String,

    /// Target node ID
    pub to: String,
}

/// Chain of Command configuration - Hierarchical delegation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChainOfCommandConfig {
    /// Name of the chain
    pub name: String,

    /// Commander Paladin (top level)
    pub commander: PaladinReference,

    /// Delegate Paladins
    pub delegates: Vec<PaladinReference>,
}

impl ChainOfCommandConfig {
    fn validate(&self) -> Result<(), CliError> {
        if self.name.is_empty() {
            return Err(CliError::MissingRequiredField {
                field: "name".to_string(),
                message: "Chain of Command name is required".to_string(),
            });
        }

        if self.delegates.is_empty() {
            return Err(CliError::ValidationError {
                message: "Chain of Command must have at least one delegate".to_string(),
            });
        }

        Ok(())
    }
}

/// Conclave configuration - Mixture of Agents pattern
///
/// Multiple expert Paladins analyze the task in parallel, then an aggregator
/// Paladin synthesizes their outputs into a comprehensive response.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConclaveConfig {
    /// Name of the conclave
    pub name: String,

    /// Expert Paladins (minimum 2 required)
    pub experts: Vec<PaladinReference>,

    /// Aggregator Paladin for synthesis
    pub aggregator: PaladinReference,

    /// Per-attempt timeout in seconds for each expert and the aggregator (optional, defaults to 300)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timeout_seconds: Option<u64>,

    /// Number of retry attempts for failed experts (optional, defaults to 2)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retry_attempts: Option<u32>,

    /// Custom synthesis prompt for aggregator (optional)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub synthesis_prompt: Option<String>,

    /// Include expert names in aggregator input (optional, defaults to true)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub include_expert_names: Option<bool>,

    /// Max tokens per expert output before truncation (optional)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_expert_output_tokens: Option<usize>,

    /// Observability level: minimal, standard, verbose (optional, defaults to standard)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub observability_level: Option<String>,
}

impl ConclaveConfig {
    fn validate(&self) -> Result<(), CliError> {
        if self.name.is_empty() {
            return Err(CliError::MissingRequiredField {
                field: "name".to_string(),
                message: "Conclave name is required".to_string(),
            });
        }

        if self.experts.len() < 2 {
            return Err(CliError::ValidationError {
                message: "Conclave requires at least 2 expert Paladins".to_string(),
            });
        }

        // Validate timeout if provided
        if let Some(timeout) = self.timeout_seconds
            && timeout == 0
        {
            return Err(CliError::ValidationError {
                message: "Timeout must be greater than 0".to_string(),
            });
        }

        // Validate observability level if provided
        if let Some(ref level) = self.observability_level {
            let valid_levels = ["minimal", "standard", "verbose"];
            if !valid_levels.contains(&level.as_str()) {
                return Err(CliError::InvalidFieldValue {
                    field: "observability_level".to_string(),
                    message: format!(
                        "must be one of: {}. Got: {}",
                        valid_levels.join(", "),
                        level
                    ),
                });
            }
        }

        Ok(())
    }
}

/// Maneuver configuration - Flow DSL-based orchestration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ManeuverConfig {
    /// Name of the maneuver
    pub name: String,

    /// Flow expression (e.g., "agent1 -> agent2", "(a, b) -> c")
    pub flow: String,

    /// List of available Paladins for the maneuver
    pub paladins: Vec<PaladinReference>,

    /// Optional visualization format (ascii or mermaid)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub visualize: Option<String>,
}

impl ManeuverConfig {
    fn validate(&self) -> Result<(), CliError> {
        if self.name.is_empty() {
            return Err(CliError::MissingRequiredField {
                field: "name".to_string(),
                message: "Maneuver name is required".to_string(),
            });
        }

        if self.flow.is_empty() {
            return Err(CliError::MissingRequiredField {
                field: "flow".to_string(),
                message: "Flow expression is required".to_string(),
            });
        }

        if self.paladins.is_empty() {
            return Err(CliError::ValidationError {
                message: "Maneuver must have at least one Paladin".to_string(),
            });
        }

        // Validate flow expression syntax
        use crate::core::platform::container::battalion::parser::FlowParser;
        FlowParser::parse(&self.flow).map_err(|e| CliError::ValidationError {
            message: format!("Invalid flow expression: {}", e),
        })?;

        Ok(())
    }
}

/// Reference to a Paladin (inline config or external file)
///
/// An entry in a battalion file takes one of three forms:
///
/// - `file: PATH`, the path of a Paladin configuration file
/// - the Paladin's own fields (`name`, `system_prompt`, `model`, `provider` and the rest of
///   [`PaladinYamlConfig`])
/// - those same fields under `inline:`
///
/// The forms are tried in this order, so an entry that holds the plain fields and an `inline:`
/// key too is read from the plain fields. The second and third forms both load as
/// [`PaladinReference::Inline`], which is written back as the plain fields.
///
/// ```rust
/// # fn main() -> Result<(), serde_yaml::Error> {
/// use paladin::application::cli::config::battalion_config::PaladinReference;
///
/// let entries: Vec<PaladinReference> = serde_yaml::from_str(
///     r#"
/// - file: "analyzer.yaml"
/// - name: "summarizer"
///   system_prompt: "Summarize the input"
///   model: "gpt-4o-mini"
///   provider:
///     type: openai
/// - inline:
///     name: "reviewer"
///     system_prompt: "Review the summary"
///     model: "gpt-4o-mini"
///     provider:
///       type: openai
/// "#,
/// )?;
///
/// assert!(matches!(entries[0], PaladinReference::File { .. }));
/// assert!(matches!(entries[1], PaladinReference::Inline(_)));
/// assert!(matches!(entries[2], PaladinReference::Inline(_)));
/// # Ok(())
/// # }
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged, from = "PaladinReferenceEntry")]
pub enum PaladinReference {
    /// Path to external Paladin config file
    File { file: String },

    /// Inline Paladin configuration
    Inline(Box<PaladinYamlConfig>),
}

/// The forms a Paladin entry is read from, tried in declaration order
#[derive(Deserialize)]
#[serde(
    untagged,
    expecting = "a Paladin entry in one of three forms: `file: PATH`, the Paladin's own fields \
                 (name, system_prompt, model, provider), or those fields under `inline:`"
)]
enum PaladinReferenceEntry {
    File { file: String },
    Plain(Box<PaladinYamlConfig>),
    Wrapped { inline: Box<PaladinYamlConfig> },
}

impl From<PaladinReferenceEntry> for PaladinReference {
    fn from(entry: PaladinReferenceEntry) -> Self {
        match entry {
            PaladinReferenceEntry::File { file } => Self::File { file },
            PaladinReferenceEntry::Plain(paladin)
            | PaladinReferenceEntry::Wrapped { inline: paladin } => Self::Inline(paladin),
        }
    }
}

fn default_true() -> bool {
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_formation_valid() {
        let config = FormationConfig {
            name: "test".to_string(),
            paladins: vec![PaladinReference::File {
                file: "paladin1.yaml".to_string(),
            }],
            pass_output_to_next: true,
        };

        assert!(config.validate().is_ok());
    }

    #[test]
    fn test_formation_empty_name() {
        let config = FormationConfig {
            name: "".to_string(),
            paladins: vec![PaladinReference::File {
                file: "paladin1.yaml".to_string(),
            }],
            pass_output_to_next: true,
        };

        assert!(matches!(
            config.validate(),
            Err(CliError::MissingRequiredField { .. })
        ));
    }

    #[test]
    fn test_phalanx_inputs_mismatch() {
        let config = PhalanxConfig {
            name: "test".to_string(),
            paladins: vec![
                PaladinReference::File {
                    file: "paladin1.yaml".to_string(),
                },
                PaladinReference::File {
                    file: "paladin2.yaml".to_string(),
                },
            ],
            inputs: Some(vec!["input1".to_string()]), // Only 1 input for 2 paladins
        };

        assert!(matches!(
            config.validate(),
            Err(CliError::ValidationError { .. })
        ));
    }

    #[test]
    fn cli_conclave_yaml_timeout_seconds_still_loads() {
        // The CLI's own conclave schema is separate from the core `ConclaveConfig` and keeps its
        // `timeout_seconds` key: `per_attempt_timeout` maps it onto `aegis.timeout` (D-23 refuses
        // the removed key on the core types only).
        let yaml = "\
type: conclave
name: panel
experts:
  - file: expert1.yaml
  - file: expert2.yaml
aggregator:
  file: aggregator.yaml
timeout_seconds: 120
";
        let config: BattalionYamlConfig =
            serde_yaml::from_str(yaml).expect("the CLI conclave YAML still loads");
        let BattalionYamlConfig::Conclave(ref conclave) = config else {
            panic!("expected a conclave config");
        };
        assert_eq!(conclave.timeout_seconds, Some(120));
        assert_eq!(conclave.experts.len(), 2);
        assert!(config.validate().is_ok());
    }

    /// The fields of one Paladin, as they stand in an entry, at no indentation.
    const PALADIN_FIELDS: &str = "\
name: analyzer
system_prompt: Analyze the input
model: gpt-4o-mini
temperature: 0.3
provider:
  type: openai
";

    fn under_inline(fields: &str) -> String {
        let indented: String = fields.lines().map(|line| format!("  {line}\n")).collect();
        format!("inline:\n{indented}")
    }

    fn inline_of(reference: PaladinReference) -> serde_json::Value {
        match reference {
            PaladinReference::Inline(paladin) => {
                serde_json::to_value(paladin).expect("a Paladin serialises")
            }
            PaladinReference::File { file } => panic!("expected an inline Paladin, got {file}"),
        }
    }

    #[test]
    fn an_entry_loads_in_each_of_its_three_forms() {
        let file: PaladinReference =
            serde_yaml::from_str("file: x.yaml\n").expect("the file form loads");
        assert!(matches!(file, PaladinReference::File { ref file } if file == "x.yaml"));

        let plain: PaladinReference =
            serde_yaml::from_str(PALADIN_FIELDS).expect("the plain fields load");
        let wrapped: PaladinReference = serde_yaml::from_str(&under_inline(PALADIN_FIELDS))
            .expect("the fields under `inline:` load");

        let plain = inline_of(plain);
        assert_eq!(plain["name"], "analyzer");
        assert_eq!(plain, inline_of(wrapped));
    }

    #[test]
    fn plain_fields_win_over_an_inline_key() {
        let other = under_inline(&PALADIN_FIELDS.replace("analyzer", "other"));
        let entry: PaladinReference = serde_yaml::from_str(&format!("{PALADIN_FIELDS}{other}"))
            .expect("the mixed entry loads");

        assert_eq!(inline_of(entry)["name"], "analyzer");
    }

    #[test]
    fn an_entry_of_no_known_form_names_the_forms() {
        let without_provider = PALADIN_FIELDS.replace("provider:\n  type: openai\n", "");

        let error = serde_yaml::from_str::<PaladinReference>(&without_provider)
            .expect_err("an entry without a provider is no Paladin")
            .to_string();

        for form in [
            "`file: PATH`",
            "name, system_prompt, model, provider",
            "`inline:`",
        ] {
            assert!(error.contains(form), "{form} is missing from: {error}");
        }
    }

    #[test]
    fn an_inline_entry_is_written_without_the_wrapper() {
        let entry: PaladinReference =
            serde_yaml::from_str(PALADIN_FIELDS).expect("the plain fields load");

        let written = serde_yaml::to_value(&entry).expect("an entry serialises");

        assert!(written.get("inline").is_none(), "{written:?}");
        assert_eq!(
            written.get("name").and_then(|value| value.as_str()),
            Some("analyzer")
        );
    }

    #[test]
    fn both_spellings_of_chain_of_command_load() {
        for spelling in ["chain-of-command", "chain_of_command"] {
            let yaml = format!(
                "type: {spelling}\nname: chain\ncommander:\n  file: c.yaml\ndelegates:\n  - file: d.yaml\n"
            );

            let config: BattalionYamlConfig =
                serde_yaml::from_str(&yaml).unwrap_or_else(|e| panic!("{spelling}: {e}"));

            assert_eq!(config.battalion_type(), "chain-of-command", "{spelling}");
        }
    }
}

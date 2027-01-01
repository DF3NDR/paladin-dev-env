//! Onboarding wizard command
//!
//! Interactive wizard to guide new users through Paladin setup

use super::provider_probe::{validate_anthropic_key, validate_deepseek_key, validate_openai_key};
use crate::application::cli::env_file;
use crate::application::cli::error::{CliError, CliResult};
use crate::application::cli::formatters::output::{OutputFormatter, chatter, notice};
use crate::application::cli::formatters::progress::Spinner;
use crate::application::cli::interactive::prompts::PromptBuilder;
use crate::application::cli::interactive::wizard::{StepResult, Wizard, WizardContext, WizardStep};
use crate::application::cli::templates::env::EnvTemplate;
use crate::config::env_utils::{EnvLookup, process_env};
use std::collections::HashMap;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

// Constants for context keys
const KEY_SELECTED_PROVIDERS: &str = "selected_providers";
const KEY_API_KEYS_PREFIX: &str = "api_key_";
const KEY_CREATE_SAMPLES: &str = "create_samples";
const KEY_ENV_ACTION: &str = "env_action";
const KEY_ENV_PROBLEM: &str = "env_problem";
const KEY_UNWRITTEN: &str = "unwritten_providers";
const KEY_VALIDATED_COUNT: &str = "validated_count";
const KEY_FAILED_PROVIDERS: &str = "failed_providers";

/// LLM Provider types
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Provider {
    OpenAI,
    Anthropic,
    DeepSeek,
}

impl Provider {
    fn name(&self) -> &'static str {
        match self {
            Provider::OpenAI => "OpenAI",
            Provider::Anthropic => "Anthropic",
            Provider::DeepSeek => "DeepSeek",
        }
    }

    fn env_var(&self) -> &'static str {
        match self {
            Provider::OpenAI => "OPENAI_API_KEY",
            Provider::Anthropic => "ANTHROPIC_API_KEY",
            Provider::DeepSeek => "DEEPSEEK_API_KEY",
        }
    }

    fn all() -> Vec<Self> {
        vec![Provider::OpenAI, Provider::Anthropic, Provider::DeepSeek]
    }

    fn from_name(name: &str) -> Option<Self> {
        match name {
            "OpenAI" => Some(Provider::OpenAI),
            "Anthropic" => Some(Provider::Anthropic),
            "DeepSeek" => Some(Provider::DeepSeek),
            _ => None,
        }
    }
}

// API key validation lives in the shared `provider_probe` module (DF-19).

/// What the wizard does with the `.env` file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum EnvFileAction {
    Merge,
    Overwrite,
    Skip,
}

impl EnvFileAction {
    /// The name kept under [`KEY_ENV_ACTION`].
    fn name(self) -> &'static str {
        match self {
            EnvFileAction::Merge => "merge",
            EnvFileAction::Overwrite => "overwrite",
            EnvFileAction::Skip => "skip",
        }
    }

    fn from_name(name: &str) -> Option<Self> {
        match name {
            "merge" => Some(EnvFileAction::Merge),
            "overwrite" => Some(EnvFileAction::Overwrite),
            "skip" => Some(EnvFileAction::Skip),
            _ => None,
        }
    }
}

/// The answers offered when `.env` exists, in the order shown.
const ENV_FILE_CHOICES: [(EnvFileAction, &str); 3] = [
    (
        EnvFileAction::Merge,
        "Merge (keep every existing line, update the keys you entered)",
    ),
    (
        EnvFileAction::Overwrite,
        "Overwrite (replace existing file)",
    ),
    (EnvFileAction::Skip, "Skip (keep existing file)"),
];

/// The index in [`ENV_FILE_CHOICES`] that is selected when the question opens.
const ENV_FILE_DEFAULT_CHOICE: usize = 0;

/// The action for the answer at `index`. An index outside the table keeps the
/// file: no unknown answer may overwrite it.
fn env_file_action(index: usize) -> EnvFileAction {
    ENV_FILE_CHOICES
        .get(index)
        .map_or(EnvFileAction::Skip, |(action, _)| *action)
}

/// Generate sample configuration files
fn generate_sample_configs(provider: &str) -> CliResult<()> {
    use crate::application::cli::templates::battalion_template::generate_battalion_template;
    use crate::application::cli::templates::paladin_template::generate_paladin_template;
    use std::fs;

    // Create examples directory if it doesn't exist
    let examples_dir = PathBuf::from("examples");
    fs::create_dir_all(&examples_dir)
        .map_err(|e| CliError::execution(format!("Failed to create examples directory: {}", e)))?;

    // Generate basic_paladin.yaml
    let basic_paladin = generate_paladin_template("Assistant", provider);
    let basic_path = examples_dir.join("basic_paladin.yaml");
    fs::write(&basic_path, basic_paladin)
        .map_err(|e| CliError::execution(format!("Failed to write basic_paladin.yaml: {}", e)))?;

    // Generate formation.yaml
    let formation = generate_battalion_template("AnalysisPipeline", "formation").map_err(|e| {
        CliError::execution(format!("Failed to generate formation template: {}", e))
    })?;
    let formation_path = examples_dir.join("formation.yaml");
    fs::write(&formation_path, formation)
        .map_err(|e| CliError::execution(format!("Failed to write formation.yaml: {}", e)))?;

    // Generate phalanx.yaml
    let phalanx = generate_battalion_template("ParallelProcessors", "phalanx")
        .map_err(|e| CliError::execution(format!("Failed to generate phalanx template: {}", e)))?;
    let phalanx_path = examples_dir.join("phalanx.yaml");
    fs::write(&phalanx_path, phalanx)
        .map_err(|e| CliError::execution(format!("Failed to write phalanx.yaml: {}", e)))?;

    // Generate paladin_with_rag.yaml - enhanced version with garrison
    let rag_paladin = generate_rag_paladin_sample(provider);
    let rag_path = examples_dir.join("paladin_with_rag.yaml");
    fs::write(&rag_path, rag_paladin).map_err(|e| {
        CliError::execution(format!("Failed to write paladin_with_rag.yaml: {}", e))
    })?;

    Ok(())
}

/// The `paladin_with_rag.yaml` sample: one Paladin with a SQLite Garrison.
fn generate_rag_paladin_sample(provider: &str) -> String {
    use crate::application::cli::templates::paladin_template::{
        default_model, temperature_setting,
    };

    format!(
        r#"# Paladin with RAG Configuration
# This Paladin includes Garrison (memory) for context retention

name: "RAGAssistant"

system_prompt: |
  You are a knowledgeable AI assistant with access to conversation history.
  Use previous context to provide more relevant and contextual responses.
  Reference prior information when appropriate.

model: "{model}"

{temperature_setting}
max_loops: 3
timeout_seconds: 300

provider:
  type: {provider}

# Enable Garrison for context/memory
garrison:
  type: sqlite
  config:
    path: "./garrison.db"
    max_entries: 100

# Optional: Add Arsenal for tool access
# arsenal:
#   mcp_servers:
#     - name: web_search
#       type: stdio
#       command: uvx
#       args:
#         - mcp-web-search
"#,
        model = default_model(provider),
        temperature_setting = temperature_setting(provider),
        provider = provider
    )
}

// Welcome Step
struct WelcomeStep;

impl WizardStep for WelcomeStep {
    fn execute(&self, _context: &mut WizardContext) -> CliResult<StepResult> {
        let formatter = OutputFormatter::new();

        formatter.header("Welcome to Paladin! 🛡️");
        chatter!();
        formatter.success("Let's get you set up with a multi-agent orchestration framework.");
        chatter!();

        chatter!("This wizard will help you:");
        chatter!("  • Configure LLM provider API keys");
        chatter!("  • Set up your environment file");
        chatter!("  • Validate API connectivity");
        chatter!("  • Generate sample configurations");
        chatter!();

        let continue_prompt = PromptBuilder::confirm("Ready to begin?")
            .with_default(true)
            .prompt()?;

        if continue_prompt {
            Ok(StepResult::Continue)
        } else {
            formatter
                .warning("Onboarding cancelled. Run 'paladin-cli onboarding' anytime to restart.");
            Ok(StepResult::Cancel)
        }
    }

    fn name(&self) -> &str {
        "Welcome"
    }
}

// Provider Selection Step
struct ProviderSelectionStep;

impl WizardStep for ProviderSelectionStep {
    fn execute(&self, context: &mut WizardContext) -> CliResult<StepResult> {
        let formatter = OutputFormatter::new();

        formatter.header("LLM Provider Selection");
        chatter!();
        notice!("Select one or more LLM providers to configure:");
        chatter!();

        let provider_options: Vec<String> = Provider::all()
            .iter()
            .map(|p| p.name().to_string())
            .collect();

        let selections = selected_providers(&formatter, || {
            PromptBuilder::multi_select(
                "Select providers (use Space to select, Enter to confirm)",
                provider_options.clone(),
            )
            .with_defaults(vec![true, false, false])
            .prompt()
        })?;

        // selections are already the provider names (Vec<String>), not indices
        context.set(KEY_SELECTED_PROVIDERS, selections.join(","));
        let selected_names = selections;

        formatter.success(&format!(
            "Selected providers: {}",
            selected_names.join(", ")
        ));
        chatter!();

        Ok(StepResult::Continue)
    }

    fn name(&self) -> &str {
        "Provider Selection"
    }
}

/// The selection that `ask` gives, asked again for as long as it is empty. Ctrl+C ends the
/// wizard at the question, as at every other.
///
/// # Errors
///
/// Fails when `ask` does, such as on a run without a terminal.
fn selected_providers(
    formatter: &OutputFormatter,
    mut ask: impl FnMut() -> CliResult<Vec<String>>,
) -> CliResult<Vec<String>> {
    loop {
        let selections = ask()?;
        if !selections.is_empty() {
            return Ok(selections);
        }
        formatter.error("At least one provider must be selected.");
    }
}

// API Key Input Step
struct ApiKeyInputStep;

impl WizardStep for ApiKeyInputStep {
    fn execute(&self, context: &mut WizardContext) -> CliResult<StepResult> {
        let formatter = OutputFormatter::new();

        formatter.header("API Key Configuration");
        chatter!();

        let provider_names = context
            .get(KEY_SELECTED_PROVIDERS)
            .ok_or_else(|| CliError::configuration("No providers selected".to_string()))?;

        let providers: Vec<Provider> = provider_names
            .split(',')
            .filter_map(Provider::from_name)
            .collect();

        let mut keys_configured = 0;

        for provider in &providers {
            notice!("Enter your {} API key:", provider.name());

            let key =
                PromptBuilder::password(&format!("{}_API_KEY", provider.name().to_uppercase()))
                    .prompt()?;

            if key.is_empty() {
                formatter.warning(&format!("Skipping {} (no key provided)", provider.name()));
                continue;
            }

            // Store API key in context
            context.set(format!("{}{}", KEY_API_KEYS_PREFIX, provider.name()), key);
            keys_configured += 1;
        }

        if keys_configured == 0 {
            formatter.error("No API keys provided. At least one is required.");
            return Ok(StepResult::Continue); // Retry
        }

        chatter!();
        formatter.success(&format!("Configured {} API key(s)", keys_configured));
        chatter!();

        Ok(StepResult::Continue)
    }

    fn name(&self) -> &str {
        "API Key Input"
    }
}

/// Outcome of the API validation step, decided only from the counted results so that a
/// failed or absent validation can never be reported to the operator as success (HYG-06).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ValidationSummary {
    /// At least one key was validated and none failed.
    AllValidated,
    /// One or more validations failed; `attempted` is `validated + failed`.
    PartialFailure { failed: usize, attempted: usize },
    /// No provider had a key to validate.
    NothingValidated,
}

impl ValidationSummary {
    /// The single summary line printed after the last per-provider result.
    fn message(&self) -> String {
        match self {
            ValidationSummary::AllValidated => "All API keys validated successfully!".to_string(),
            ValidationSummary::PartialFailure { failed, attempted } => {
                format!(
                    "{} of {} API key validations failed; setup continues",
                    failed, attempted
                )
            }
            ValidationSummary::NothingValidated => "No API keys were validated".to_string(),
        }
    }
}

/// Pure decision: success only when nothing failed and at least one key validated.
fn validation_summary(validated: usize, failed: usize) -> ValidationSummary {
    if failed > 0 {
        ValidationSummary::PartialFailure {
            failed,
            attempted: validated + failed,
        }
    } else if validated > 0 {
        ValidationSummary::AllValidated
    } else {
        ValidationSummary::NothingValidated
    }
}

/// Keep the result of the validation step for the closing screen: a count and
/// provider names, never a key or an error text.
fn record_validation(context: &mut WizardContext, validated: usize, failed: &[&str]) {
    context.set(KEY_VALIDATED_COUNT, validated.to_string());
    context.set(KEY_FAILED_PROVIDERS, failed.join(","));
}

// API Validation Step
struct ApiValidationStep;

impl WizardStep for ApiValidationStep {
    fn execute(&self, context: &mut WizardContext) -> CliResult<StepResult> {
        let formatter = OutputFormatter::new();

        formatter.header("API Validation");
        chatter!();
        chatter!("Testing API connectivity...");
        chatter!();

        let provider_names = context
            .get(KEY_SELECTED_PROVIDERS)
            .ok_or_else(|| CliError::configuration("No providers selected".to_string()))?;

        let providers: Vec<Provider> = provider_names
            .split(',')
            .filter_map(Provider::from_name)
            .collect();

        // Counters are local to this call, so a second run of the step starts from zero.
        // Providers without a key are skipped and counted in neither.
        let mut validated: usize = 0;
        let mut failed: Vec<&'static str> = Vec::new();

        for provider in &providers {
            let key_name = format!("{}{}", KEY_API_KEYS_PREFIX, provider.name());
            if let Some(api_key) = context.get(&key_name) {
                let spinner = Spinner::new(format!("Validating {}...", provider.name()));

                // Validate API key with actual API call
                let validation_result = tokio::task::block_in_place(|| {
                    tokio::runtime::Handle::current().block_on(async {
                        match provider {
                            Provider::OpenAI => validate_openai_key(api_key).await,
                            Provider::Anthropic => validate_anthropic_key(api_key).await,
                            Provider::DeepSeek => validate_deepseek_key(api_key).await,
                        }
                    })
                });

                match validation_result {
                    Ok(_) => {
                        validated += 1;
                        spinner.finish_with_message(format!("{} ✓", provider.name()));
                    }
                    Err(e) => {
                        failed.push(provider.name());
                        spinner.finish_with_message(format!("{} ✗", provider.name()));
                        // Quiet mode draws no spinner, so name the failed provider here.
                        if formatter.is_quiet() {
                            eprintln!("{} ✗", provider.name());
                        }
                        formatter.error(&format!("Validation failed: {}", e));
                        chatter!();
                        formatter.warning("You can continue setup, but verify your API key later.");
                        chatter!();
                    }
                }
            }
        }

        record_validation(context, validated, &failed);

        chatter!();
        let summary = validation_summary(validated, failed.len());
        match summary {
            ValidationSummary::AllValidated => formatter.success(&summary.message()),
            ValidationSummary::PartialFailure { .. } => formatter.warning(&summary.message()),
            ValidationSummary::NothingValidated => formatter.info(&summary.message()),
        }
        chatter!();

        Ok(StepResult::Continue)
    }

    fn name(&self) -> &str {
        "API Validation"
    }
}

// Environment File Step
struct EnvFileStep;

impl WizardStep for EnvFileStep {
    fn execute(&self, context: &mut WizardContext) -> CliResult<StepResult> {
        let formatter = OutputFormatter::new();

        formatter.header("Environment File Setup");
        chatter!();

        let env_path = PathBuf::from(".env");
        let env_exists = env_path.exists();

        let action = if env_exists {
            formatter.warning(&format!("Found existing file: {}", env_path.display()));
            chatter!();

            let labels: Vec<String> = ENV_FILE_CHOICES
                .iter()
                .map(|(_, label)| (*label).to_string())
                .collect();
            let choice = PromptBuilder::select("How should we proceed?", labels)
                .with_default(ENV_FILE_DEFAULT_CHOICE)
                .prompt_index()?;

            env_file_action(choice)
        } else {
            chatter!("Creating new .env file...");
            EnvFileAction::Overwrite
        };

        context.set(KEY_ENV_ACTION, action.name());
        // Only Skip leaves entered keys unwritten.
        record_unwritten(context, &[]);

        match action {
            EnvFileAction::Skip => {
                formatter.info("Keeping existing .env file");
                let entered = entered_keys(context)?;
                let entered: Vec<(Provider, &str)> = entered
                    .iter()
                    .map(|(provider, key)| (*provider, key.as_str()))
                    .collect();
                let unwritten = unsupplied_providers(&entered, &process_env, &env_path);
                record_unwritten(context, &unwritten);
            }
            EnvFileAction::Merge => {
                let problem = write_env_file(context, true)?;
                formatter.success("Merged with existing .env file");
                report_env_problem(context, &formatter, problem.as_deref());
            }
            EnvFileAction::Overwrite => {
                let problem = write_env_file(context, false)?;
                formatter.success("Created .env file");
                report_env_problem(context, &formatter, problem.as_deref());
            }
        }

        chatter!();
        Ok(StepResult::Continue)
    }

    fn name(&self) -> &str {
        "Environment File"
    }
}

/// What to say before the samples are offered when OpenAI is not among `selected`, the
/// comma-separated names of the selected providers: the two Battalion samples name `openai`.
fn battalion_samples_notice(selected: &str) -> Option<&'static str> {
    let openai_selected = selected
        .split(',')
        .filter_map(Provider::from_name)
        .any(|provider| provider == Provider::OpenAI);
    (!openai_selected).then_some(
        "You did not select OpenAI. The two Battalion samples, formation.yaml and phalanx.yaml, \
         use OpenAI whatever you selected and need OPENAI_API_KEY to run.",
    )
}

// Sample Configurations Step
struct SampleConfigsStep;

impl WizardStep for SampleConfigsStep {
    fn execute(&self, context: &mut WizardContext) -> CliResult<StepResult> {
        let formatter = OutputFormatter::new();

        formatter.header("Sample Configurations");
        chatter!();

        if let Some(notice) = context
            .get(KEY_SELECTED_PROVIDERS)
            .and_then(battalion_samples_notice)
        {
            formatter.warning(notice);
            chatter!();
        }

        let create = PromptBuilder::confirm("Create sample configuration files?")
            .with_default(true)
            .prompt()?;

        if create {
            let spinner = Spinner::new("Generating samples...");

            // Get the first configured provider for sample generation
            let provider = context
                .get(KEY_SELECTED_PROVIDERS)
                .and_then(|providers| providers.split(',').next().map(String::from))
                .unwrap_or_else(|| "openai".to_string())
                .to_lowercase();

            // Generate sample configuration files
            let result = generate_sample_configs(&provider);

            match result {
                Ok(_) => {
                    spinner.finish_with_message("Sample files created");

                    chatter!();
                    chatter!("  • examples/basic_paladin.yaml");
                    chatter!("  • examples/formation.yaml");
                    chatter!("  • examples/phalanx.yaml");
                    chatter!("  • examples/paladin_with_rag.yaml");

                    context.set(KEY_CREATE_SAMPLES, "true");
                }
                Err(e) => {
                    spinner.finish_with_message("Failed to create samples");
                    formatter.error(&format!("Error generating samples: {}", e));
                    formatter.warning("You can manually create configuration files later.");
                }
            }
        } else {
            formatter.info("Skipped sample generation");
        }

        chatter!();
        Ok(StepResult::Continue)
    }

    fn name(&self) -> &str {
        "Sample Configurations"
    }
}

/// What the wizard recorded about this run. It holds no key and no error text.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct SetupFacts {
    validated: usize,
    failed: Vec<String>,
    env_action: Option<EnvFileAction>,
    /// Why the written `.env` will not load or give the entered keys. It holds no value.
    env_problem: Option<String>,
    /// The providers whose entered key `paladin-cli` will not use, because `.env` was kept.
    unwritten: Vec<String>,
    samples_created: bool,
}

impl SetupFacts {
    /// The facts the earlier steps stored. A fact that was not stored counts as
    /// not having happened.
    fn from_context(context: &WizardContext) -> Self {
        Self {
            validated: context
                .get(KEY_VALIDATED_COUNT)
                .and_then(|count| count.parse().ok())
                .unwrap_or(0),
            failed: context
                .get(KEY_FAILED_PROVIDERS)
                .into_iter()
                .flat_map(|names| names.split(','))
                .filter(|name| !name.is_empty())
                .map(String::from)
                .collect(),
            env_action: context
                .get(KEY_ENV_ACTION)
                .and_then(EnvFileAction::from_name),
            env_problem: context.get(KEY_ENV_PROBLEM).map(String::from),
            unwritten: context
                .get(KEY_UNWRITTEN)
                .into_iter()
                .flat_map(|names| names.split(','))
                .filter(|name| !name.is_empty())
                .map(String::from)
                .collect(),
            samples_created: context.contains(KEY_CREATE_SAMPLES),
        }
    }
}

/// What the closing screen says.
#[derive(Debug, Clone, PartialEq, Eq)]
struct SetupSummary {
    headline: &'static str,
    /// Whether the environment may be called ready.
    ready: bool,
    /// What to say about key validation.
    notice: Option<String>,
    /// What to say about the `.env` file: why the written one will not load, or which entered
    /// keys a kept one does not give.
    env_notice: Option<String>,
    completed: Vec<String>,
}

/// What to say when the written `.env` will not load or give the entered keys.
fn env_notice(problem: &str) -> String {
    format!(
        "The .env file will not load as written. {problem}. Fix it, then run \
         'paladin-cli setup-check'."
    )
}

/// What to say when Skip left keys out of `.env` that nothing else gives.
fn unwritten_notice(providers: &[String]) -> String {
    format!(
        "The keys you entered were not written to .env. paladin-cli has no key, or one that was \
         not checked, for {}. Add the key to .env, then run 'paladin-cli setup-check'.",
        providers.join(", ")
    )
}

/// The providers of `entered` for which `paladin-cli` would not use the entered key when the
/// `.env` file at `path` stays as it is and `env` is the environment.
///
/// A variable that is set wins over the file, also when it is empty; otherwise the file has to
/// load and give the entered key (see [`env_file::load_problem`]).
fn unsupplied_providers(
    entered: &[(Provider, &str)],
    env: EnvLookup<'_>,
    path: &Path,
) -> Vec<&'static str> {
    entered
        .iter()
        .filter(|(provider, key)| match env(provider.env_var()) {
            Some(value) => value != *key,
            None => env_file::load_problem(path, &[(provider.env_var(), key)]).is_some(),
        })
        .map(|(provider, _)| provider.name())
        .collect()
}

/// The closing screen for `facts`. The environment is ready when the validation
/// step ([`validation_summary`]) found every key valid, so the two cannot
/// disagree, and `paladin-cli` will use those keys: the written `.env` loads and gives them,
/// or, after Skip, the environment or the kept file does.
fn setup_summary(facts: &SetupFacts) -> SetupSummary {
    let notice = match validation_summary(facts.validated, facts.failed.len()) {
        ValidationSummary::AllValidated => None,
        ValidationSummary::PartialFailure { .. } => Some(format!(
            "API key validation failed for {}. Check the key, then run 'paladin-cli setup-check'.",
            facts.failed.join(", ")
        )),
        ValidationSummary::NothingValidated => Some(
            "No API key was validated. Add a key to .env, then run 'paladin-cli setup-check'."
                .to_string(),
        ),
    };
    let env_notice = facts
        .env_problem
        .as_deref()
        .map(env_notice)
        .or_else(|| (!facts.unwritten.is_empty()).then(|| unwritten_notice(&facts.unwritten)));
    let ready = notice.is_none() && env_notice.is_none();

    let mut completed = Vec::new();
    // A validated key that nothing gives to `paladin-cli` configures no provider.
    if facts.validated > 0 && facts.unwritten.is_empty() {
        completed.push(format!("Configured {} LLM provider(s)", facts.validated));
    }
    match facts.env_action {
        Some(EnvFileAction::Merge) => {
            completed.push("Merged into existing .env file".to_string());
        }
        Some(EnvFileAction::Overwrite) => completed.push("Created .env file".to_string()),
        Some(EnvFileAction::Skip) => {
            completed.push("Kept existing .env file unchanged".to_string());
        }
        None => {}
    }
    if facts.samples_created {
        completed.push("Generated sample configurations".to_string());
    }

    SetupSummary {
        headline: if ready {
            "Setup Complete! 🎉"
        } else {
            "Setup finished with warnings"
        },
        ready,
        notice,
        env_notice,
        completed,
    }
}

/// Keep the providers whose entered key `paladin-cli` will not use, for the closing screen.
fn record_unwritten(context: &mut WizardContext, providers: &[&str]) {
    context.set(KEY_UNWRITTEN, providers.join(","));
}

/// Keep why the written `.env` will not load, for the closing screen.
fn record_env_problem(context: &mut WizardContext, problem: Option<&str>) {
    match problem {
        Some(problem) => context.set(KEY_ENV_PROBLEM, problem),
        None => {
            context.remove(KEY_ENV_PROBLEM);
        }
    }
}

/// Warn about the `.env` just written, and keep the reason for the closing screen.
fn report_env_problem(
    context: &mut WizardContext,
    formatter: &OutputFormatter,
    problem: Option<&str>,
) {
    record_env_problem(context, problem);
    if let Some(problem) = problem {
        formatter.warning(&env_notice(problem));
    }
}

// Summary Step
struct SummaryStep;

impl WizardStep for SummaryStep {
    fn execute(&self, context: &mut WizardContext) -> CliResult<StepResult> {
        let formatter = OutputFormatter::new();
        let summary = setup_summary(&SetupFacts::from_context(context));

        formatter.header(summary.headline);
        chatter!();

        if summary.ready {
            formatter.success("Your Paladin environment is ready!");
            chatter!();
        }

        for notice in [&summary.notice, &summary.env_notice].into_iter().flatten() {
            formatter.warning(notice);
            chatter!();
        }

        if !summary.completed.is_empty() {
            println!("Completed:");
            for item in &summary.completed {
                println!("  ✓ {item}");
            }
            chatter!();
        }

        formatter.box_message(&[
            "Next Steps:",
            "1. Run 'paladin-cli setup-check' to verify your configuration",
            "2. Try the examples in the examples/ directory",
            "3. Run 'paladin-cli features' to explore available commands",
            "4. Read the docs at https://github.com/DF3NDR/paladin",
        ]);

        chatter!();
        Ok(StepResult::Complete)
    }

    fn name(&self) -> &str {
        "Summary"
    }
}

/// Write .env file with API keys, and say why the written file will not load or
/// give those keys, if so (see [`write_env_file_for`]).
///
/// The file is replaced in one step, and on unix has mode 0600 (see [`write_env_file_at`]).
fn write_env_file(context: &WizardContext, merge: bool) -> CliResult<Option<String>> {
    let api_keys = entered_keys(context)?
        .into_iter()
        .map(|(provider, key)| (provider.env_var().to_string(), key))
        .collect();

    write_env_file_for(Path::new(".env"), &api_keys, merge)
}

/// The key entered for each selected provider that has one, in the order of selection.
fn entered_keys(context: &WizardContext) -> CliResult<Vec<(Provider, String)>> {
    let provider_names = context
        .get(KEY_SELECTED_PROVIDERS)
        .ok_or_else(|| CliError::configuration("No providers selected".to_string()))?;

    Ok(provider_names
        .split(',')
        .filter_map(Provider::from_name)
        .filter_map(|provider| {
            let key = context.get(&format!("{}{}", KEY_API_KEYS_PREFIX, provider.name()))?;
            Some((provider, key.to_string()))
        })
        .collect())
}

/// Write the collected keys to the `.env` file at `path`, merging with what the
/// file holds when `merge` is set.
///
/// Separate from [`write_env_file`] so tests can target an explicit path.
///
/// The result is `None` when the written file loads and gives the collected keys,
/// and otherwise the reason, which holds no value (see
/// [`env_file::load_problem`]).
///
/// # Errors
///
/// A Merge fails, and writes nothing, when the file exists but cannot be read as
/// text. Only a file that is not there counts as absent.
fn write_env_file_for(
    path: &Path,
    api_keys: &HashMap<String, String>,
    merge: bool,
) -> CliResult<Option<String>> {
    let existing_content = if merge {
        match std::fs::read_to_string(path) {
            Ok(content) => Some(content),
            Err(error) if error.kind() == ErrorKind::NotFound => None,
            // The message names the kind of failure only: the file holds secrets.
            Err(error) => {
                return Err(CliError::configuration(format!(
                    "Could not read the existing .env file, so it was left unchanged: {}",
                    error.kind()
                )));
            }
        }
    } else {
        None
    };

    let template = EnvTemplate::new();
    let content = template
        .generate(api_keys, existing_content.as_deref())
        .map_err(|e| CliError::configuration(format!("Template error: {}", e)))?;

    write_env_file_at(path, &content)?;

    let mut entered: Vec<(&str, &str)> = api_keys
        .iter()
        .map(|(name, key)| (name.as_str(), key.as_str()))
        .collect();
    entered.sort_unstable();
    Ok(env_file::load_problem(path, &entered))
}

/// Write `content` to `path` as the whole `.env` file.
///
/// Separate from [`write_env_file`] so tests can target an explicit path instead of
/// changing the working directory (tests run in parallel).
///
/// The file is replaced, not written over (see [`replace_env_file`]). On unix the result has
/// mode 0600, as it holds provider API keys (WR-04).
fn write_env_file_at(path: &Path, content: &str) -> std::io::Result<()> {
    use std::io::Write;

    replace_env_file(path, |file| file.write_all(content.as_bytes()))
}

/// Replace the `.env` file at `path` with what `write` puts into a new file.
///
/// The new file is made in the same directory, owner-only from the start, and renamed over the
/// old one once it is written and on disk. When any step fails, the old file is what it was and
/// the new file is removed. A symbolic link keeps pointing where it did: its target is replaced.
///
/// # Errors
///
/// Fails when the file exists and may not be written to, when no file can be made beside it,
/// when `write` fails, or when the new file cannot be renamed over the old one.
fn replace_env_file(
    path: &Path,
    write: impl FnOnce(&mut std::fs::File) -> std::io::Result<()>,
) -> std::io::Result<()> {
    let target = link_target(path)?;
    // A rename would replace a file that is protected against writing. Opening it without
    // truncating changes nothing and keeps such a file refused.
    match std::fs::OpenOptions::new().write(true).open(&target) {
        Ok(_) => {}
        Err(error) if error.kind() == ErrorKind::NotFound => {}
        Err(error) => return Err(error),
    }
    let directory = target
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));

    // Removed when dropped, so every early return below leaves nothing behind.
    let mut temporary = tempfile::Builder::new()
        .prefix(".env.")
        .suffix(".tmp")
        .tempfile_in(directory)?;
    // The file is created 0600 less the umask; set the mode so the umask does not decide it.
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        temporary
            .as_file()
            .set_permissions(std::fs::Permissions::from_mode(0o600))?;
    }
    write(temporary.as_file_mut())?;
    temporary.as_file().sync_all()?;
    temporary.persist(&target).map_err(|failed| failed.error)?;
    Ok(())
}

/// The file that `path` names once every symbolic link is followed, which may not exist yet.
fn link_target(path: &Path) -> std::io::Result<PathBuf> {
    // The limit Linux applies to one path.
    const MAX_LINKS: usize = 40;

    let mut target = path.to_path_buf();
    for _ in 0..MAX_LINKS {
        // An error means that this is no link, or is not there: it is the file to replace.
        let Ok(link) = std::fs::read_link(&target) else {
            return Ok(target);
        };
        target = match target.parent() {
            Some(parent) => parent.join(link),
            None => link,
        };
    }
    Err(std::io::Error::other("too many levels of symbolic links"))
}

/// Run the onboarding wizard
pub async fn run_onboarding() -> CliResult<()> {
    let wizard = Wizard::new()
        .add_step(Box::new(WelcomeStep))
        .add_step(Box::new(ProviderSelectionStep))
        .add_step(Box::new(ApiKeyInputStep))
        .add_step(Box::new(ApiValidationStep))
        .add_step(Box::new(EnvFileStep))
        .add_step(Box::new(SampleConfigsStep))
        .add_step(Box::new(SummaryStep))
        .with_resume();

    // Run wizard
    wizard.run().map_err(|e| CliError::Other(e.to_string()))?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio;

    #[test]
    fn validation_summary_all_validated_is_success() {
        let summary = validation_summary(2, 0);
        assert_eq!(summary, ValidationSummary::AllValidated);
        assert_eq!(summary.message(), "All API keys validated successfully!");
    }

    #[test]
    fn validation_summary_one_validated_one_failed_is_partial_failure() {
        let summary = validation_summary(1, 1);
        assert_eq!(
            summary,
            ValidationSummary::PartialFailure {
                failed: 1,
                attempted: 2
            }
        );
        assert_eq!(
            summary.message(),
            "1 of 2 API key validations failed; setup continues"
        );
    }

    #[test]
    fn validation_summary_only_failures_is_never_success() {
        let summary = validation_summary(0, 1);
        assert_eq!(
            summary.message(),
            "1 of 1 API key validations failed; setup continues"
        );
        assert_ne!(summary, ValidationSummary::AllValidated);
    }

    #[test]
    fn validation_summary_nothing_attempted_is_not_success() {
        let summary = validation_summary(0, 0);
        assert_eq!(summary, ValidationSummary::NothingValidated);
        assert_eq!(summary.message(), "No API keys were validated");
    }

    /// D-04: Merge is listed first and is the preselected answer.
    #[test]
    fn merge_is_the_first_and_default_env_file_choice() {
        assert_eq!(ENV_FILE_CHOICES[0].0, EnvFileAction::Merge);
        assert_eq!(
            ENV_FILE_CHOICES[ENV_FILE_DEFAULT_CHOICE].0,
            EnvFileAction::Merge
        );
    }

    /// An answer outside the list must never overwrite the file.
    #[test]
    fn env_file_action_follows_the_list_and_keeps_the_file_otherwise() {
        assert_eq!(env_file_action(0), EnvFileAction::Merge);
        assert_eq!(env_file_action(1), EnvFileAction::Overwrite);
        assert_eq!(env_file_action(2), EnvFileAction::Skip);
        assert_eq!(env_file_action(3), EnvFileAction::Skip);
        assert_eq!(env_file_action(usize::MAX), EnvFileAction::Skip);
    }

    #[test]
    fn every_env_file_label_starts_with_its_action() {
        for (action, label) in ENV_FILE_CHOICES {
            assert!(
                label.to_lowercase().starts_with(action.name()),
                "{label} does not start with {}",
                action.name()
            );
        }
    }

    fn facts(validated: usize, failed: &[&str], action: EnvFileAction) -> SetupFacts {
        SetupFacts {
            validated,
            failed: failed.iter().map(|name| (*name).to_string()).collect(),
            env_action: Some(action),
            env_problem: None,
            unwritten: Vec::new(),
            samples_created: false,
        }
    }

    fn has_line(summary: &SetupSummary, line: &str) -> bool {
        summary.completed.iter().any(|item| item == line)
    }

    #[test]
    fn the_environment_is_ready_when_every_key_validated() {
        let summary = setup_summary(&facts(2, &[], EnvFileAction::Merge));

        assert_eq!(summary.headline, "Setup Complete! 🎉");
        assert!(summary.ready);
        assert_eq!(summary.notice, None);
        assert!(has_line(&summary, "Configured 2 LLM provider(s)"));
    }

    #[test]
    fn a_failed_key_is_named_and_the_environment_is_not_ready() {
        let summary = setup_summary(&facts(1, &["OpenAI"], EnvFileAction::Merge));

        assert_eq!(summary.headline, "Setup finished with warnings");
        assert!(!summary.ready);
        let notice = summary.notice.clone().unwrap_or_default();
        assert!(notice.contains("OpenAI"), "{notice}");
        assert!(notice.contains("paladin-cli setup-check"), "{notice}");
        assert!(has_line(&summary, "Configured 1 LLM provider(s)"));
    }

    #[test]
    fn no_validated_key_is_not_ready_and_configures_no_provider() {
        let summary = setup_summary(&facts(0, &[], EnvFileAction::Overwrite));

        assert_eq!(summary.headline, "Setup finished with warnings");
        assert!(!summary.ready);
        let notice = summary.notice.clone().unwrap_or_default();
        assert!(notice.contains("No API key was validated"), "{notice}");
        assert!(
            !summary
                .completed
                .iter()
                .any(|item| item.contains("Configured")),
            "{:?}",
            summary.completed
        );
    }

    /// The closing step prints `notice` through the formatter's `warning`, which quiet
    /// mode sends to stderr, and the ready line through `success`, which it drops. So a
    /// run that is not ready must always carry a notice.
    #[test]
    fn a_run_that_is_not_ready_always_has_a_notice_to_warn_with() {
        for (validated, failed) in [(1, &[][..]), (1, &["OpenAI"]), (0, &["OpenAI"]), (0, &[])] {
            let summary = setup_summary(&facts(validated, failed, EnvFileAction::Merge));

            assert_eq!(
                summary.ready,
                summary.notice.is_none(),
                "{validated} validated, {failed:?} failed"
            );
            assert_eq!(summary.ready, validated > 0 && failed.is_empty());
        }
    }

    #[test]
    fn the_closing_screen_says_what_happened_to_the_env_file() {
        let line = |action| setup_summary(&facts(1, &[], action)).completed;

        assert!(line(EnvFileAction::Merge).contains(&"Merged into existing .env file".to_string()));
        assert!(line(EnvFileAction::Overwrite).contains(&"Created .env file".to_string()));

        let skipped = line(EnvFileAction::Skip);
        assert!(skipped.contains(&"Kept existing .env file unchanged".to_string()));
        assert!(
            !skipped.iter().any(|item| item.contains("Created")
                || item.contains("Merged")
                || item.contains("updated")),
            "{skipped:?}"
        );
    }

    #[test]
    fn a_context_with_no_stored_fact_is_the_no_key_case() {
        let summary = setup_summary(&SetupFacts::from_context(&WizardContext::new()));

        assert_eq!(summary.headline, "Setup finished with warnings");
        assert!(!summary.ready);
        let notice = summary.notice.unwrap_or_default();
        assert!(notice.contains("No API key was validated"), "{notice}");
        assert!(summary.completed.is_empty(), "{:?}", summary.completed);
    }

    #[test]
    fn the_stored_validation_result_reaches_the_closing_screen() {
        let mut context = WizardContext::new();
        record_validation(&mut context, 1, &["OpenAI", "DeepSeek"]);
        context.set(KEY_ENV_ACTION, EnvFileAction::Skip.name());
        context.set(KEY_CREATE_SAMPLES, "true");

        assert_eq!(
            SetupFacts::from_context(&context),
            SetupFacts {
                validated: 1,
                failed: vec!["OpenAI".to_string(), "DeepSeek".to_string()],
                env_action: Some(EnvFileAction::Skip),
                env_problem: None,
                unwritten: Vec::new(),
                samples_created: true,
            }
        );
    }

    const ENTERED: &str = "test-key-not-a-secret-wr01";

    /// The problem reported after writing `entered` as the OpenAI key over `existing`, and the
    /// text the file then holds.
    fn written_over(existing: &str, entered: &str, merge: bool) -> (Option<String>, String) {
        let dir = tempfile::TempDir::new().unwrap();
        let path = dir.path().join(".env");
        std::fs::write(&path, existing).unwrap();
        let keys = HashMap::from([("OPENAI_API_KEY".to_string(), entered.to_string())]);

        let problem = write_env_file_for(&path, &keys, merge).unwrap();

        (problem, std::fs::read_to_string(&path).unwrap())
    }

    /// WR-01 (70.1-REVIEW): the file the wizard wrote may not give the CLI the keys entered.
    #[test]
    fn writing_reports_a_file_that_will_not_load() {
        for (existing, reason) in [
            // The key is appended after the line at which loading stops.
            ("GREETING=hello world\n", "Line 1 could not be read"),
            // The key is read, and the lines below the bad one are not.
            (
                "OPENAI_API_KEY=old\nGREETING=hello world\n",
                "Line 2 could not be read",
            ),
            ("LD_LIBRARY_PATH=\n", "The file names LD_LIBRARY_PATH,"),
            ("A=1\nDATA=${HOME}/data\n", "Line 2 sets DATA "),
        ] {
            let (problem, written) = written_over(existing, ENTERED, true);

            let problem = problem.unwrap_or_default();
            assert!(problem.starts_with(reason), "{existing:?}: {problem:?}");
            for text in [ENTERED, "hello", "/data"] {
                assert!(!problem.contains(text), "{problem}");
            }
            assert!(written.contains(ENTERED), "the key must still be written");
        }
    }

    #[test]
    fn writing_a_file_that_loads_reports_nothing() {
        for merge in [true, false] {
            let (problem, _) = written_over("# note\nCUSTOM='a$b'\n", ENTERED, merge);

            assert_eq!(problem, None, "merge: {merge}");
        }
        // Overwrite drops the line that stopped the load.
        assert_eq!(
            written_over("GREETING=hello world\n", ENTERED, false).0,
            None
        );
    }

    /// A key that an unquoted value would lose is quoted, so the file gives it back.
    #[test]
    fn writing_keeps_a_key_with_special_characters() {
        for merge in [true, false] {
            let (problem, _) = written_over("OPENAI_API_KEY=old\n", "half one #$two '\\", merge);

            assert_eq!(problem, None, "merge: {merge}");
        }
    }

    /// No way of writing it makes the loader take a NUL byte.
    #[test]
    fn writing_reports_a_key_that_the_file_cannot_keep() {
        let (problem, _) = written_over("", "half-one\0half-two", false);

        let problem = problem.unwrap_or_default();
        assert!(
            problem.starts_with("The file could not be read"),
            "{problem:?}"
        );
        assert!(!problem.contains("half"), "{problem}");
    }

    #[test]
    fn a_validated_key_is_not_enough_when_the_env_file_will_not_load() {
        let reason = "Line 1 could not be read; that line and the lines after it were not loaded";
        let facts = SetupFacts {
            env_problem: Some(reason.to_string()),
            ..facts(1, &[], EnvFileAction::Merge)
        };

        let summary = setup_summary(&facts);

        assert_eq!(summary.headline, "Setup finished with warnings");
        assert!(!summary.ready);
        assert_eq!(summary.notice, None);
        let notice = summary.env_notice.unwrap_or_default();
        assert!(notice.contains("will not load"), "{notice}");
        assert!(notice.contains(reason), "{notice}");
        assert!(notice.contains("paladin-cli setup-check"), "{notice}");
    }

    /// The reverse also holds (HYG-11): a file that loads does not make a failed key ready.
    #[test]
    fn a_file_that_loads_is_not_enough_when_no_key_validated() {
        let summary = setup_summary(&facts(0, &["OpenAI"], EnvFileAction::Merge));

        assert!(!summary.ready);
        assert_eq!(summary.env_notice, None);
        assert!(summary.notice.is_some());
    }

    /// The providers for which `paladin-cli` would not use the entered key after Skip, when the
    /// environment holds `exported` and the kept `.env` holds `content`.
    fn unwritten_after_skip(content: &str, exported: &[(&str, &str)]) -> Vec<&'static str> {
        let dir = tempfile::TempDir::new().unwrap();
        let path = dir.path().join(".env");
        std::fs::write(&path, content).unwrap();
        let entered = [
            (Provider::OpenAI, ENTERED),
            (Provider::Anthropic, "test-key-not-a-secret-other"),
        ];
        let env = |name: &str| {
            exported
                .iter()
                .find(|(found, _)| *found == name)
                .map(|(_, value)| (*value).to_string())
        };

        unsupplied_providers(&entered, &env, &path)
    }

    #[test]
    fn after_skip_a_key_counts_only_when_the_environment_or_the_env_file_gives_it() {
        let both =
            format!("OPENAI_API_KEY={ENTERED}\nANTHROPIC_API_KEY=test-key-not-a-secret-other\n");
        let openai = ("OPENAI_API_KEY", ENTERED);
        let anthropic = ("ANTHROPIC_API_KEY", "test-key-not-a-secret-other");

        assert!(unwritten_after_skip(&both, &[]).is_empty());
        assert!(unwritten_after_skip("", &[openai, anthropic]).is_empty());
        assert!(unwritten_after_skip(&both, &[openai]).is_empty());
        assert_eq!(unwritten_after_skip("", &[]), ["OpenAI", "Anthropic"]);
        assert_eq!(unwritten_after_skip("", &[openai]), ["Anthropic"]);
        // Another key in the file is one that was not checked.
        assert_eq!(
            unwritten_after_skip("OPENAI_API_KEY=old\n", &[anthropic]),
            ["OpenAI"]
        );
        // An exported value wins over the file, also when it is empty.
        assert_eq!(
            unwritten_after_skip(&both, &[("OPENAI_API_KEY", "")]),
            ["OpenAI"]
        );
    }

    #[test]
    fn keys_that_were_not_written_keep_the_environment_from_being_ready() {
        let facts = SetupFacts {
            unwritten: vec!["OpenAI".to_string()],
            ..facts(1, &[], EnvFileAction::Skip)
        };

        let summary = setup_summary(&facts);

        assert_eq!(summary.headline, "Setup finished with warnings");
        assert!(!summary.ready);
        let notice = summary.env_notice.clone().unwrap_or_default();
        assert!(notice.contains("were not written"), "{notice}");
        assert!(notice.contains("OpenAI"), "{notice}");
        assert!(notice.contains("paladin-cli setup-check"), "{notice}");
        assert!(has_line(&summary, "Kept existing .env file unchanged"));
        assert!(
            !summary
                .completed
                .iter()
                .any(|item| item.contains("Configured")),
            "{:?}",
            summary.completed
        );
    }

    #[test]
    fn the_stored_unwritten_providers_reach_the_closing_screen() {
        let mut context = WizardContext::new();

        record_unwritten(&mut context, &["OpenAI", "DeepSeek"]);
        assert_eq!(
            SetupFacts::from_context(&context).unwritten,
            ["OpenAI", "DeepSeek"]
        );

        record_unwritten(&mut context, &[]);
        assert!(SetupFacts::from_context(&context).unwritten.is_empty());
    }

    #[test]
    fn the_stored_env_problem_reaches_the_closing_screen_and_a_later_write_clears_it() {
        let mut context = WizardContext::new();

        record_env_problem(&mut context, Some("Line 1 could not be read"));
        assert_eq!(
            SetupFacts::from_context(&context).env_problem.as_deref(),
            Some("Line 1 could not be read")
        );

        record_env_problem(&mut context, None);
        assert_eq!(SetupFacts::from_context(&context).env_problem, None);
    }

    /// A selected provider without a key is neither validated nor failed, and
    /// no request is sent for it.
    #[test]
    fn the_validation_step_stores_its_result_when_no_key_was_entered() {
        let mut context = WizardContext::new();
        context.set(KEY_SELECTED_PROVIDERS, "OpenAI");

        ApiValidationStep.execute(&mut context).unwrap();

        assert_eq!(context.get(KEY_VALIDATED_COUNT), Some("0"));
        assert_eq!(context.get(KEY_FAILED_PROVIDERS), Some(""));
    }

    #[test]
    fn test_provider_enum_name() {
        assert_eq!(Provider::OpenAI.name(), "OpenAI");
        assert_eq!(Provider::Anthropic.name(), "Anthropic");
        assert_eq!(Provider::DeepSeek.name(), "DeepSeek");
    }

    #[test]
    fn test_provider_env_var() {
        assert_eq!(Provider::OpenAI.env_var(), "OPENAI_API_KEY");
        assert_eq!(Provider::Anthropic.env_var(), "ANTHROPIC_API_KEY");
        assert_eq!(Provider::DeepSeek.env_var(), "DEEPSEEK_API_KEY");
    }

    #[test]
    fn test_provider_from_name() {
        assert_eq!(Provider::from_name("OpenAI"), Some(Provider::OpenAI));
        assert_eq!(Provider::from_name("Anthropic"), Some(Provider::Anthropic));
        assert_eq!(Provider::from_name("DeepSeek"), Some(Provider::DeepSeek));
        assert_eq!(Provider::from_name("Invalid"), None);
    }

    #[test]
    fn test_provider_all() {
        let providers = Provider::all();
        assert_eq!(providers.len(), 3);
        assert!(providers.contains(&Provider::OpenAI));
        assert!(providers.contains(&Provider::Anthropic));
        assert!(providers.contains(&Provider::DeepSeek));
    }

    #[tokio::test]
    #[ignore] // Requires valid API key
    async fn test_validate_openai_key_invalid() {
        let result = validate_openai_key("invalid-key-12345").await;
        assert!(result.is_err());
    }

    #[tokio::test]
    #[ignore] // Requires valid API key
    async fn test_validate_anthropic_key_invalid() {
        let result = validate_anthropic_key("invalid-key-12345").await;
        assert!(result.is_err());
    }

    #[tokio::test]
    #[ignore] // Requires valid API key
    async fn test_validate_deepseek_key_invalid() {
        let result = validate_deepseek_key("invalid-key-12345").await;
        assert!(result.is_err());
    }

    #[test]
    fn test_generate_sample_configs() {
        use std::fs;
        use tempfile::TempDir;

        // Create temporary directory for testing
        let temp_dir = TempDir::new().unwrap();
        let original_dir = std::env::current_dir().unwrap();

        // Change to temp directory
        std::env::set_current_dir(temp_dir.path()).unwrap();

        // Test generation for each provider
        for provider in &["openai", "anthropic", "deepseek"] {
            let result = generate_sample_configs(provider);
            assert!(
                result.is_ok(),
                "Failed to generate configs for {}",
                provider
            );

            // Verify files were created
            assert!(temp_dir.path().join("examples/basic_paladin.yaml").exists());
            assert!(temp_dir.path().join("examples/formation.yaml").exists());
            assert!(temp_dir.path().join("examples/phalanx.yaml").exists());
            assert!(
                temp_dir
                    .path()
                    .join("examples/paladin_with_rag.yaml")
                    .exists()
            );

            // Clean up for next iteration
            fs::remove_dir_all(temp_dir.path().join("examples")).unwrap();
        }

        // Restore original directory
        std::env::set_current_dir(original_dir).unwrap();
    }

    /// The generated battalion samples name `openai` whatever was selected, so the step that
    /// offers them says so when OpenAI was not selected.
    #[test]
    fn the_battalion_samples_are_said_to_need_openai_when_it_was_not_selected() {
        use crate::application::cli::templates::battalion_template::generate_battalion_template;

        for selected in ["Anthropic", "DeepSeek", "Anthropic,DeepSeek"] {
            let notice = battalion_samples_notice(selected).unwrap_or_default();

            assert!(notice.contains("OPENAI_API_KEY"), "{selected}: {notice}");
            assert!(notice.contains("formation.yaml"), "{notice}");
            assert!(notice.contains("phalanx.yaml"), "{notice}");
        }
        for selected in ["OpenAI", "OpenAI,Anthropic"] {
            assert_eq!(battalion_samples_notice(selected), None, "{selected}");
        }
        // The text holds as long as this does.
        for pattern in ["formation", "phalanx"] {
            let sample = generate_battalion_template("Sample", pattern).unwrap();
            assert!(sample.contains("type: openai"), "{sample}");
        }
    }

    /// An empty answer is asked again until a provider is selected.
    #[test]
    fn an_empty_selection_asks_again() {
        let mut answers = vec![vec![], vec![], vec!["Anthropic".to_string()]].into_iter();
        let mut asked = 0;

        let selected = selected_providers(&OutputFormatter::new(), || {
            asked += 1;
            Ok(answers.next().expect("no question after the answer"))
        })
        .unwrap();

        assert_eq!(selected, ["Anthropic"]);
        assert_eq!(asked, 3);
    }

    /// A question that cannot be asked, such as on a run without a terminal, ends the wizard.
    #[test]
    fn a_selection_that_cannot_be_asked_is_not_asked_again() {
        let mut asked = 0;

        let result = selected_providers(&OutputFormatter::new(), || {
            asked += 1;
            Err(CliError::user_input("not a terminal"))
        });

        assert!(result.is_err());
        assert_eq!(asked, 1);
    }

    #[test]
    fn test_wizard_step_names() {
        assert_eq!(WelcomeStep.name(), "Welcome");
        assert_eq!(ProviderSelectionStep.name(), "Provider Selection");
        assert_eq!(ApiKeyInputStep.name(), "API Key Input");
        assert_eq!(ApiValidationStep.name(), "API Validation");
        assert_eq!(EnvFileStep.name(), "Environment File");
        assert_eq!(SampleConfigsStep.name(), "Sample Configurations");
        assert_eq!(SummaryStep.name(), "Summary");
    }

    #[cfg(unix)]
    fn mode_of(path: &Path) -> u32 {
        use std::os::unix::fs::PermissionsExt;
        std::fs::metadata(path)
            .expect("the .env file must exist")
            .permissions()
            .mode()
            & 0o777
    }

    /// WR-04 (56-REVIEW): a new `.env` holds provider API keys and must be owner-only.
    #[cfg(unix)]
    #[test]
    fn write_env_file_at_creates_a_new_file_at_mode_0600() {
        let dir = tempfile::TempDir::new().unwrap();
        let path = dir.path().join(".env");

        write_env_file_at(&path, "OPENAI_API_KEY=test-key-not-a-secret-wr04\n").unwrap();

        assert_eq!(
            std::fs::read_to_string(&path).unwrap(),
            "OPENAI_API_KEY=test-key-not-a-secret-wr04\n"
        );
        assert_eq!(mode_of(&path), 0o600, "a new .env must be created 0600");
    }

    /// WR-04 (56-REVIEW): an existing wider file is narrowed before any key is written.
    #[cfg(unix)]
    #[test]
    fn write_env_file_at_narrows_an_existing_0644_file_to_0600() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::TempDir::new().unwrap();
        let path = dir.path().join(".env");
        std::fs::write(&path, "OLD_VALUE_THAT_IS_LONGER_THAN_THE_NEW_TEXT=1\n").unwrap();
        // Explicit chmod so the umask cannot hide the defect.
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o644)).unwrap();
        assert_eq!(mode_of(&path), 0o644);

        write_env_file_at(&path, "NEW=2\n").unwrap();

        assert_eq!(std::fs::read_to_string(&path).unwrap(), "NEW=2\n");
        assert_eq!(mode_of(&path), 0o600, "an existing .env must end 0600");
    }

    /// WR-04 (56-REVIEW): an already-private file stays private.
    #[cfg(unix)]
    #[test]
    fn write_env_file_at_keeps_an_existing_0600_file_at_0600() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::TempDir::new().unwrap();
        let path = dir.path().join(".env");
        std::fs::write(&path, "OLD=1\n").unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600)).unwrap();

        write_env_file_at(&path, "NEW=2\n").unwrap();

        assert_eq!(std::fs::read_to_string(&path).unwrap(), "NEW=2\n");
        assert_eq!(mode_of(&path), 0o600);
    }

    /// WR-03 (70.1-REVIEW): the file is replaced, never emptied and filled again, so the old
    /// content is whole until the new one is. A second name for the old file shows which.
    #[cfg(unix)]
    #[test]
    fn write_env_file_at_replaces_the_file_instead_of_truncating_it() {
        let dir = tempfile::TempDir::new().unwrap();
        let path = dir.path().join(".env");
        let old = dir.path().join("old-env");
        std::fs::write(&path, "OLD=1\n").unwrap();
        std::fs::hard_link(&path, &old).unwrap();

        write_env_file_at(&path, "NEW=2\n").unwrap();

        assert_eq!(std::fs::read_to_string(&path).unwrap(), "NEW=2\n");
        assert_eq!(std::fs::read_to_string(&old).unwrap(), "OLD=1\n");
    }

    /// The names in `dir`, sorted.
    fn names_in(dir: &Path) -> Vec<String> {
        let mut names: Vec<String> = std::fs::read_dir(dir)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        names.sort();
        names
    }

    /// WR-03: a write that fails part of the way leaves the old file and no other.
    #[test]
    fn a_write_that_fails_leaves_the_env_file_and_no_temporary_file() {
        use std::io::Write;

        let dir = tempfile::TempDir::new().unwrap();
        let path = dir.path().join(".env");
        std::fs::write(&path, "OLD=1\n").unwrap();

        let error = replace_env_file(&path, |file| {
            file.write_all(b"NEW")?;
            Err(std::io::Error::other("disk full"))
        })
        .expect_err("the failed write is reported");

        assert_eq!(error.to_string(), "disk full");
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "OLD=1\n");
        assert_eq!(names_in(dir.path()), [".env"]);
    }

    /// WR-03: a rename that cannot be done leaves no temporary file either.
    #[test]
    fn a_path_that_cannot_be_replaced_leaves_no_temporary_file() {
        let dir = tempfile::TempDir::new().unwrap();
        let path = dir.path().join(".env");
        std::fs::create_dir(&path).unwrap();

        write_env_file_at(&path, "NEW=2\n").expect_err("a directory is not replaced");

        assert_eq!(names_in(dir.path()), [".env"]);
        assert!(path.is_dir());
    }

    /// WR-03: the new file is owner-only before the first byte of a key is written to it.
    #[cfg(unix)]
    #[test]
    fn the_new_env_file_is_owner_only_before_any_byte_is_written() {
        use std::os::unix::fs::PermissionsExt;

        let dir = tempfile::TempDir::new().unwrap();
        let mut seen = None;

        replace_env_file(&dir.path().join(".env"), |file| {
            let metadata = file.metadata()?;
            seen = Some((metadata.len(), metadata.permissions().mode() & 0o777));
            Ok(())
        })
        .unwrap();

        assert_eq!(seen, Some((0, 0o600)));
    }

    /// A `.env` that is a link keeps pointing at its target, which gets the new text.
    #[cfg(unix)]
    #[test]
    fn a_linked_env_file_keeps_its_link() {
        let dir = tempfile::TempDir::new().unwrap();
        let elsewhere = dir.path().join("shared");
        std::fs::create_dir(&elsewhere).unwrap();
        let target = elsewhere.join("env");
        let path = dir.path().join(".env");
        std::os::unix::fs::symlink("shared/env", &path).unwrap();

        // First through a link that points at no file yet, then at the file just made.
        for content in ["FIRST=1\n", "SECOND=2\n"] {
            write_env_file_at(&path, content).unwrap();

            assert!(std::fs::symlink_metadata(&path).unwrap().is_symlink());
            assert_eq!(std::fs::read_to_string(&target).unwrap(), content);
            assert_eq!(mode_of(&target), 0o600);
            assert_eq!(names_in(&elsewhere), ["env"]);
        }
    }

    /// HYG-10: the acceptance fixture of the Merge defect, on a real file.
    #[test]
    fn merge_into_an_existing_file_keeps_every_line() {
        let dir = tempfile::TempDir::new().unwrap();
        let path = dir.path().join(".env");
        std::fs::write(
            &path,
            "# my own note\n\nZAI_API_KEY=zai-value\nOPENAI_API_KEY=old\nCUSTOM_VAR=1\n",
        )
        .unwrap();
        let api_keys = HashMap::from([(Provider::OpenAI.env_var().to_string(), "new".to_string())]);

        write_env_file_for(&path, &api_keys, true).unwrap();

        let written = std::fs::read_to_string(&path).unwrap();
        let first_five: String = written.split_inclusive('\n').take(5).collect();
        assert_eq!(
            first_five,
            "# my own note\n\nZAI_API_KEY=zai-value\nOPENAI_API_KEY=new\nCUSTOM_VAR=1\n"
        );
        #[cfg(unix)]
        assert_eq!(mode_of(&path), 0o600, "a merged .env must be 0600");
        assert_eq!(
            std::fs::read_dir(dir.path()).unwrap().count(),
            1,
            "no backup or temporary file may be left next to .env"
        );
    }

    /// HYG-10: a `.env` that cannot be read as text is not an absent one.
    #[test]
    fn merge_refuses_a_file_it_cannot_read() {
        let dir = tempfile::TempDir::new().unwrap();
        let path = dir.path().join(".env");
        let bytes = [0xFF, 0xFE, 0x41];
        std::fs::write(&path, bytes).unwrap();
        let api_keys = HashMap::from([(Provider::OpenAI.env_var().to_string(), "new".to_string())]);

        let error = write_env_file_for(&path, &api_keys, true)
            .expect_err("an unreadable .env must stop the wizard");

        assert_eq!(std::fs::read(&path).unwrap(), bytes);
        let message = error.to_string();
        assert!(
            message.contains("so it was left unchanged: invalid data"),
            "{message}"
        );
    }

    /// HYG-10: a Merge with no file yet creates one.
    #[test]
    fn merge_into_a_missing_file_creates_it() {
        let dir = tempfile::TempDir::new().unwrap();
        let path = dir.path().join(".env");
        let api_keys = HashMap::from([(Provider::OpenAI.env_var().to_string(), "new".to_string())]);

        write_env_file_for(&path, &api_keys, true).unwrap();

        let written = std::fs::read_to_string(&path).unwrap();
        assert!(
            written.lines().any(|line| line == "OPENAI_API_KEY=new"),
            "{written}"
        );
        #[cfg(unix)]
        assert_eq!(mode_of(&path), 0o600, "a new .env must be 0600");
    }

    /// The wizard's second Paladin sample is as runnable for Anthropic as the template one.
    #[cfg(feature = "llm-anthropic")]
    #[tokio::test]
    async fn the_anthropic_rag_sample_is_runnable() {
        use crate::application::cli::templates::paladin_template::anthropic_sample;

        anthropic_sample::assert_runnable(&generate_rag_paladin_sample("anthropic")).await;
    }
}

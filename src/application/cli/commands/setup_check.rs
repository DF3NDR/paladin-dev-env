//! Setup check command
//!
//! Validates the Paladin environment setup including:
//! - CLI version and Rust toolchain
//! - Environment variables and .env file
//! - LLM provider connectivity (OpenAI, Anthropic, DeepSeek)
//! - Optional service connectivity (Redis, Qdrant)

use super::provider_probe::{validate_anthropic_key, validate_deepseek_key, validate_openai_key};
use crate::application::cli::env_file::EnvFileReport;
use crate::application::cli::error::{CliError, CliResult};
use crate::application::cli::formatters::output::{OutputFormatter, chatter};
use crate::application::cli::formatters::progress::Spinner;
use crate::config::env_utils::{EnvLookup, process_env};
use reqwest::Client;
use std::path::Path;
use std::process::Command;
use std::time::Duration;

/// Validation result for a specific check
#[derive(Debug, Clone, PartialEq, Eq)]
enum CheckStatus {
    Pass,
    Warn(String),
    Fail(String),
    Skip(String),
}

/// Category of check being performed
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CheckCategory {
    System,
    Environment,
    Provider,
    Service,
}

/// The order the sections print in (D-12): the order of the enum's variants.
const CATEGORY_ORDER: [CheckCategory; 4] = [
    CheckCategory::System,
    CheckCategory::Environment,
    CheckCategory::Provider,
    CheckCategory::Service,
];

impl CheckCategory {
    fn label(&self) -> &str {
        match self {
            CheckCategory::System => "System",
            CheckCategory::Environment => "Environment",
            CheckCategory::Provider => "LLM Provider",
            CheckCategory::Service => "Service",
        }
    }
}

/// Result of a single validation check
struct CheckResult {
    category: CheckCategory,
    name: String,
    status: CheckStatus,
    /// Printed in parentheses after the name.
    detail: Option<String>,
}

impl CheckResult {
    fn new(category: CheckCategory, name: impl Into<String>, status: CheckStatus) -> Self {
        Self {
            category,
            name: name.into(),
            status,
            detail: None,
        }
    }

    fn with_detail(mut self, detail: impl Into<String>) -> Self {
        self.detail = Some(detail.into());
        self
    }

    /// The text of the row after its mark.
    fn title(&self) -> String {
        match &self.detail {
            Some(detail) => format!("{} ({})", self.name, detail),
            None => self.name.clone(),
        }
    }
}

// API key validation lives in the shared `provider_probe` module (DF-19).

/// Check Redis connectivity
async fn check_redis_connectivity(redis_url: &str) -> CliResult<()> {
    // For now, just validate the URL format
    // Full redis connectivity check would require redis client dependency
    if redis_url.starts_with("redis://") || redis_url.starts_with("rediss://") {
        Ok(())
    } else {
        // WR-03: the value is never echoed. A malformed URL may still carry a
        // password (`redis:/:<pw>@host`), and this text reaches the terminal and CI logs.
        Err(CliError::configuration(
            "Invalid Redis URL format: expected a redis:// or rediss:// URL (value not shown)",
        ))
    }
}

/// Check Qdrant connectivity
async fn check_qdrant_connectivity(qdrant_url: &str) -> CliResult<()> {
    let client = Client::builder()
        .timeout(Duration::from_secs(5))
        .build()
        .map_err(|e| CliError::execution(format!("Failed to create HTTP client: {}", e)))?;

    // Try to get collections list
    let url = format!("{}/collections", qdrant_url.trim_end_matches('/'));
    let response = client
        .get(&url)
        .send()
        .await
        // WR-03: reqwest appends the request URL to its error text, and a credential
        // in the query string would reach the terminal and CI logs with it.
        .map_err(|e| {
            CliError::execution(format!("Qdrant connection failed: {}", e.without_url()))
        })?;

    if response.status().is_success() {
        Ok(())
    } else {
        Err(CliError::execution(format!(
            "Qdrant API check failed ({})",
            response.status()
        )))
    }
}

// Check Functions

/// Check Paladin CLI version
fn check_cli_version() -> CheckResult {
    let version = env!("CARGO_PKG_VERSION");
    CheckResult::new(
        CheckCategory::System,
        format!("Paladin CLI v{}", version),
        CheckStatus::Pass,
    )
}

/// Check Rust toolchain version
fn check_rust_version() -> CheckResult {
    let output = Command::new("rustc")
        .arg("--version")
        .output()
        .ok()
        .and_then(|o| String::from_utf8(o.stdout).ok())
        .map(|s| s.trim().to_string());

    match output {
        Some(version) => CheckResult::new(
            CheckCategory::System,
            format!("Rust Toolchain ({})", version),
            CheckStatus::Pass,
        ),
        None => CheckResult::new(
            CheckCategory::System,
            "Rust Toolchain",
            CheckStatus::Fail("Could not detect Rust toolchain".into()),
        ),
    }
}

/// The `.env file` row. `load_ran` says whether this process loaded the file.
fn check_env_file(env_file: &EnvFileReport, load_ran: bool) -> CheckResult {
    let row = |status| CheckResult::new(CheckCategory::Environment, ".env file", status);
    if !env_file.found {
        return row(CheckStatus::Warn(
            "Not found - run 'paladin-cli onboarding' to create".into(),
        ));
    }
    match env_file.warning() {
        Some(warning) => {
            let detail = if env_file.unreadable || env_file.refused.is_some() {
                "not loaded"
            } else {
                "partly loaded"
            };
            row(CheckStatus::Warn(warning)).with_detail(detail)
        }
        None => {
            let detail = if load_ran { "loaded" } else { "not loaded" };
            row(CheckStatus::Pass).with_detail(detail)
        }
    }
}

/// The row of a provider whose key is configured, with where the key came from.
fn provider_row(
    name: &str,
    variable: &str,
    env_file: &EnvFileReport,
    outcome: CliResult<()>,
) -> CheckResult {
    let status = match outcome {
        Ok(()) => CheckStatus::Pass,
        Err(e) => CheckStatus::Fail(format!("API validation failed: {}", e)),
    };
    let origin = if env_file.supplied.contains(variable) {
        "key from .env"
    } else {
        "key from environment"
    };
    CheckResult::new(CheckCategory::Provider, name, status).with_detail(origin)
}

/// Check OpenAI configuration
async fn check_openai(env: EnvLookup<'_>, env_file: &EnvFileReport) -> CheckResult {
    match env("OPENAI_API_KEY") {
        Some(api_key) if !api_key.is_empty() => provider_row(
            "OpenAI",
            "OPENAI_API_KEY",
            env_file,
            validate_openai_key(&api_key).await,
        ),
        _ => CheckResult::new(
            CheckCategory::Provider,
            "OpenAI",
            CheckStatus::Skip("OPENAI_API_KEY not configured".into()),
        ),
    }
}

/// Check Anthropic configuration
async fn check_anthropic(env: EnvLookup<'_>, env_file: &EnvFileReport) -> CheckResult {
    match env("ANTHROPIC_API_KEY") {
        Some(api_key) if !api_key.is_empty() => provider_row(
            "Anthropic",
            "ANTHROPIC_API_KEY",
            env_file,
            validate_anthropic_key(&api_key).await,
        ),
        _ => CheckResult::new(
            CheckCategory::Provider,
            "Anthropic",
            CheckStatus::Skip("ANTHROPIC_API_KEY not configured".into()),
        ),
    }
}

/// Check DeepSeek configuration
async fn check_deepseek(env: EnvLookup<'_>, env_file: &EnvFileReport) -> CheckResult {
    match env("DEEPSEEK_API_KEY") {
        Some(api_key) if !api_key.is_empty() => provider_row(
            "DeepSeek",
            "DEEPSEEK_API_KEY",
            env_file,
            validate_deepseek_key(&api_key).await,
        ),
        _ => CheckResult::new(
            CheckCategory::Provider,
            "DeepSeek",
            CheckStatus::Skip("DEEPSEEK_API_KEY not configured".into()),
        ),
    }
}

/// Check Redis configuration and connectivity
async fn check_redis(env: EnvLookup<'_>) -> CheckResult {
    match env("REDIS_URL") {
        Some(redis_url) if !redis_url.is_empty() => {
            match check_redis_connectivity(&redis_url).await {
                Ok(_) => CheckResult::new(CheckCategory::Service, "Redis", CheckStatus::Pass),
                Err(e) => CheckResult::new(
                    CheckCategory::Service,
                    "Redis",
                    CheckStatus::Fail(format!("Connection failed: {}", e)),
                ),
            }
        }
        _ => CheckResult::new(
            CheckCategory::Service,
            "Redis",
            CheckStatus::Skip("REDIS_URL not configured".into()),
        ),
    }
}

/// Check Qdrant configuration and connectivity
async fn check_qdrant(env: EnvLookup<'_>) -> CheckResult {
    match env("QDRANT_URL") {
        Some(qdrant_url) if !qdrant_url.is_empty() => {
            match check_qdrant_connectivity(&qdrant_url).await {
                Ok(_) => CheckResult::new(CheckCategory::Service, "Qdrant", CheckStatus::Pass),
                Err(e) => CheckResult::new(
                    CheckCategory::Service,
                    "Qdrant",
                    CheckStatus::Fail(format!("Connection failed: {}", e)),
                ),
            }
        }
        _ => CheckResult::new(
            CheckCategory::Service,
            "Qdrant",
            CheckStatus::Skip("QDRANT_URL not configured".into()),
        ),
    }
}

/// Run environment setup checks without having loaded `.env`.
///
/// The `.env file` row says whether the file exists and that it was not loaded, and every
/// configured key is reported as coming from the environment. To report what a loaded file
/// supplied, use [`run_setup_check_with_env_file`].
pub async fn run_setup_check(verbose: bool) -> Result<i32, CliError> {
    let env_file = EnvFileReport {
        found: Path::new(".env").exists(),
        ..EnvFileReport::default()
    };
    run_checks(verbose, &env_file, false).await
}

/// Run environment setup checks after `.env` was loaded, and say where each key came from.
///
/// `env_file` is the report of [`load`](crate::application::cli::env_file::load). The checks
/// read the process environment, and the report only labels what they find.
///
/// The returned exit code is `0` when no row failed and there is no warning, `1` when a row
/// failed, and `2` when nothing failed and there is a warning: a `.env` file that is missing,
/// malformed, unreadable or refused.
///
/// # Errors
///
/// Returns a [`CliError`] when the checks themselves cannot run. A failed check is a row and an
/// exit code, not an error.
///
/// # Examples
///
/// The call contacts each provider whose key is configured, so this example is not run.
///
/// ```rust,no_run
/// use paladin::application::cli::commands::setup_check::run_setup_check_with_env_file;
/// use paladin::application::cli::env_file;
/// use std::path::Path;
///
/// fn main() -> Result<(), Box<dyn std::error::Error>> {
///     // Load before the runtime starts: see `env_file::load`.
///     let report = env_file::load(Path::new(".env"));
///     let runtime = tokio::runtime::Runtime::new()?;
///     let exit_code = runtime.block_on(run_setup_check_with_env_file(false, &report))?;
///     std::process::exit(exit_code);
/// }
/// ```
pub async fn run_setup_check_with_env_file(
    verbose: bool,
    env_file: &EnvFileReport,
) -> Result<i32, CliError> {
    run_checks(verbose, env_file, true).await
}

/// Runs every check and prints the rows and the summary.
async fn run_checks(
    verbose: bool,
    env_file: &EnvFileReport,
    load_ran: bool,
) -> Result<i32, CliError> {
    let formatter = OutputFormatter::new();

    formatter.header("Paladin Setup Check");
    chatter!();

    // Collect all checks
    let mut results = Vec::new();

    // System checks
    results.push(check_cli_version());
    results.push(check_rust_version());

    // Environment checks
    results.push(check_env_file(env_file, load_ran));

    // Provider checks (with async validation)
    let spinner = Spinner::new("Checking LLM providers...");
    results.push(check_openai(&process_env, env_file).await);
    results.push(check_anthropic(&process_env, env_file).await);
    results.push(check_deepseek(&process_env, env_file).await);
    spinner.finish_with_message("LLM provider checks complete");
    chatter!();

    // Service checks
    let spinner = Spinner::new("Checking optional services...");
    results.push(check_redis(&process_env).await);
    results.push(check_qdrant(&process_env).await);
    spinner.finish_with_message("Service checks complete");
    chatter!();

    // Display results by category, in a fixed order
    let mut has_failures = false;
    let mut has_warnings = false;

    for category in CATEGORY_ORDER {
        chatter!("{}:", category.label());
        for check in results.iter().filter(|r| r.category == category) {
            match &check.status {
                CheckStatus::Pass => {
                    chatter!("  ✓ {}", check.title());
                    if verbose {
                        formatter.info("  All checks passed");
                    }
                }
                CheckStatus::Warn(msg) => {
                    has_warnings = true;
                    println!("  ⚠ {}", check.title());
                    formatter.warning(&format!("  {}", msg));
                }
                CheckStatus::Fail(msg) => {
                    has_failures = true;
                    println!("  ✗ {}", check.title());
                    formatter.error(&format!("  {}", msg));
                }
                CheckStatus::Skip(msg) => {
                    // Printed without `--verbose` too, so that no heading is bare (D-13).
                    chatter!("  ○ {}", check.title());
                    formatter.info(&format!("  {}", msg));
                }
            }
        }
        chatter!();
    }

    // Summary
    let pass_count = results
        .iter()
        .filter(|r| matches!(r.status, CheckStatus::Pass))
        .count();
    let warn_count = results
        .iter()
        .filter(|r| matches!(r.status, CheckStatus::Warn(_)))
        .count();
    let fail_count = results
        .iter()
        .filter(|r| matches!(r.status, CheckStatus::Fail(_)))
        .count();
    let skip_count = results
        .iter()
        .filter(|r| matches!(r.status, CheckStatus::Skip(_)))
        .count();

    formatter.header("Summary");
    chatter!("  Passed: {}", pass_count);
    if warn_count > 0 {
        chatter!("  Warnings: {}", warn_count);
    }
    if fail_count > 0 {
        chatter!("  Failed: {}", fail_count);
    }
    if verbose && skip_count > 0 {
        chatter!("  Skipped: {}", skip_count);
    }
    chatter!();

    // Exit code. A quiet run says nothing more: the rows already carry the failures and
    // the warnings, and `error` and `warning` would repeat them on stderr.
    let exit_code = if has_failures {
        if !formatter.is_quiet() {
            formatter.error("Setup check failed - please address the errors above");
        }
        1
    } else if has_warnings {
        if !formatter.is_quiet() {
            formatter.warning("Setup check completed with warnings");
        }
        2
    } else {
        formatter.success("All checks passed! ✨");
        0
    };

    chatter!();
    if exit_code > 0 {
        formatter.box_message(&[
            "Next Steps:",
            "1. Run 'paladin-cli onboarding' to configure missing providers",
            "2. Verify environment variables in your .env file",
            "3. Run 'paladin-cli setup-check' again to verify",
        ]);
    }

    Ok(exit_code)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_check_cli_version() {
        let result = check_cli_version();
        assert_eq!(result.status, CheckStatus::Pass);
    }

    #[test]
    fn test_check_rust_version() {
        let result = check_rust_version();
        // Should either pass or fail, never skip
        assert!(matches!(
            result.status,
            CheckStatus::Pass | CheckStatus::Fail(_)
        ));
    }

    #[test]
    fn test_check_env_file() {
        let found = EnvFileReport {
            found: true,
            ..EnvFileReport::default()
        };
        let bad_line = EnvFileReport {
            bad_line: Some(3),
            ..found.clone()
        };
        let unreadable = EnvFileReport {
            unreadable: true,
            ..found.clone()
        };

        let refused = EnvFileReport {
            refused: Some("LD_PRELOAD".to_string()),
            ..found.clone()
        };

        let absent = check_env_file(&EnvFileReport::default(), true);
        assert!(matches!(absent.status, CheckStatus::Warn(_)));
        assert_eq!(absent.title(), ".env file");

        for (report, load_ran, warns, title) in [
            (&found, true, false, ".env file (loaded)"),
            (&found, false, false, ".env file (not loaded)"),
            (&bad_line, true, true, ".env file (partly loaded)"),
            (&unreadable, true, true, ".env file (not loaded)"),
            (&refused, true, true, ".env file (not loaded)"),
        ] {
            let row = check_env_file(report, load_ran);
            assert_eq!(row.title(), title);
            assert_eq!(matches!(row.status, CheckStatus::Warn(_)), warns, "{title}");
            assert_eq!(row.status == CheckStatus::Pass, !warns, "{title}");
        }
    }

    /// A passing provider row needs a provider, so the two outcomes are passed in here.
    #[test]
    fn a_configured_provider_row_says_where_its_key_came_from() {
        let from_file = EnvFileReport {
            found: true,
            supplied: ["OPENAI_API_KEY".to_string()].into(),
            ..EnvFileReport::default()
        };

        for (report, title) in [
            (&from_file, "OpenAI (key from .env)"),
            (&EnvFileReport::default(), "OpenAI (key from environment)"),
        ] {
            let passed = provider_row("OpenAI", "OPENAI_API_KEY", report, Ok(()));
            let failed = provider_row(
                "OpenAI",
                "OPENAI_API_KEY",
                report,
                Err(CliError::execution("refused")),
            );

            assert_eq!(passed.status, CheckStatus::Pass);
            assert!(matches!(failed.status, CheckStatus::Fail(_)));
            assert_eq!(passed.title(), title);
            assert_eq!(failed.title(), title);
        }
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

    #[tokio::test]
    async fn test_check_openai_no_env() {
        // An empty lookup stands for "OPENAI_API_KEY is not set": the check
        // is skipped and nothing touches the process environment (HYG-07).
        let none = |_: &str| None;
        let result = check_openai(&none, &EnvFileReport::default()).await;
        assert!(matches!(result.status, CheckStatus::Skip(_)));
    }

    #[tokio::test]
    async fn test_check_openai_empty_value_is_skipped() {
        // A key present but empty counts as not configured, so no network
        // validation is attempted.
        let empty = |name: &str| (name == "OPENAI_API_KEY").then(String::new);
        let result = check_openai(&empty, &EnvFileReport::default()).await;
        assert!(matches!(result.status, CheckStatus::Skip(_)));
    }

    #[tokio::test]
    async fn test_check_provider_and_service_readers_use_the_lookup() {
        let none = |_: &str| None;
        let env_file = EnvFileReport::default();
        for result in [
            check_anthropic(&none, &env_file).await,
            check_deepseek(&none, &env_file).await,
            check_redis(&none).await,
            check_qdrant(&none).await,
        ] {
            assert!(
                matches!(result.status, CheckStatus::Skip(_)),
                "an unset variable must skip, got {:?}",
                result.status
            );
        }
    }

    #[tokio::test]
    async fn test_check_redis_invalid_url() {
        let result = check_redis_connectivity("invalid-url").await;
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_check_redis_valid_url_format() {
        let result = check_redis_connectivity("redis://localhost:6379").await;
        assert!(result.is_ok());
    }

    /// WR-03 (56-REVIEW): the malformed-scheme error must carry none of the URL.
    #[tokio::test]
    async fn check_redis_format_error_does_not_echo_the_value() {
        const PW: &str = "test-key-not-a-secret-wr03-redis";
        for url in [
            format!("redis:/:{PW}@host"),
            format!("valkey://:{PW}@host"),
            format!("http://u:{PW}@host"),
        ] {
            let err = check_redis_connectivity(&url)
                .await
                .expect_err("a malformed-scheme URL must be rejected");
            let display = err.to_string();
            let debug = format!("{err:?}");
            assert!(
                !display.contains(PW),
                "the Redis format error Display must not carry the URL password"
            );
            assert!(
                !debug.contains(PW),
                "the Redis format error Debug must not carry the URL password"
            );
            assert!(
                display.contains(
                    "Invalid Redis URL format: expected a redis:// or rediss:// URL (value not shown)"
                ),
                "the Redis format error must use the fixed value-free text"
            );
        }
    }

    /// WR-03 (56-REVIEW): a failed Qdrant request must not print the URL credentials.
    ///
    /// reqwest strips URL userinfo from its own error text, but it still echoes a
    /// credential carried in the query string, so both forms are pinned here.
    #[tokio::test]
    async fn check_qdrant_failure_does_not_echo_the_url_credentials() {
        const PW: &str = "test-key-not-a-secret-wr03-qdrant";
        // Loopback port 1 refuses the connection, so no external network is used.
        for url in [
            format!("http://user:{PW}@127.0.0.1:1"),
            format!("http://127.0.0.1:1?api-key={PW}"),
        ] {
            let err = check_qdrant_connectivity(&url)
                .await
                .expect_err("a refused loopback connection must be an error");
            let display = err.to_string();
            let debug = format!("{err:?}");
            assert!(
                !display.contains(PW),
                "the Qdrant failure Display must not carry the URL credentials"
            );
            assert!(
                !debug.contains(PW),
                "the Qdrant failure Debug must not carry the URL credentials"
            );
        }
    }
}

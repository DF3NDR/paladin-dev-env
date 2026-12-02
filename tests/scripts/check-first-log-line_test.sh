#!/usr/bin/env bash
# check-first-log-line_test.sh
#
# Committed regression harness for scripts/check-first-log-line.sh (Phase 59,
# GATE-08, second half). Same house pattern as check-key-shapes_test.sh and
# check-doc-models_test.sh: every fixture is built under one `mktemp -d`
# scratch directory removed on exit, and the guard is pointed at a fixture
# through the test-only FIRST_LOG_LINE_ROOT seam.
#
# The planted whole-config log line is the v0.11.0 defect (DF-07):
#   info!("Loaded configuration: {:?}", config);
# which printed every API key at startup. The fixtures below hold no
# credential value; the defect is the shape of the log call, not a secret.
#
# Failing cases are asserted FIRST ("prove it fails"), then passing cases, then
# the real tree, and last a checksum assertion that this run mutated nothing.
#
# Usage:  ./tests/scripts/check-first-log-line_test.sh
#         Or via `make test-shell-guards`.
# Exit:   0 if every assertion passes; non-zero otherwise.

set -uo pipefail

WORKSPACE_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
GUARD="${WORKSPACE_ROOT}/scripts/check-first-log-line.sh"

if [ ! -f "${GUARD}" ]; then
    echo "ERROR: guard script not found at ${GUARD}" >&2
    exit 1
fi

SCRATCH="$(mktemp -d "${TMPDIR:-/tmp}/check-first-log-line-test.XXXXXX")"
cleanup() {
    rm -rf "${SCRATCH}"
}
trap cleanup EXIT

FAILED=0
ASSERTIONS=0

real_sums() {
    (
        cd "${WORKSPACE_ROOT}" || exit 1
        git ls-files -z | xargs -0 cksum 2>/dev/null
    )
}
BEFORE_SUMS="$(real_sums)"

# fresh NAME -> a new fixture root SCRATCH/NAME with a clean src/main.rs and one
# clean src/bin/x.rs; $FX is set to it.
fresh() {
    FX="${SCRATCH}/$1"
    mkdir -p "${FX}/src/bin"
    printf '%s\n' \
        'fn main() {' \
        '    let addr = "0.0.0.0:8080";' \
        '    info!("listening on {}", addr);' \
        '}' >"${FX}/src/main.rs"
    printf '%s\n' \
        'fn main() {' \
        '    println!("hello");' \
        '}' >"${FX}/src/bin/x.rs"
}

# put FILE TEXT -> writes TEXT (may span lines) as the content of FILE, relative
# to $FX.
put() {
    mkdir -p "$(dirname "${FX}/$1")"
    printf '%s\n' "$2" >"${FX}/$1"
}

# run_guard ROOT -> sets $LAST_OUTPUT and $LAST_STATUS.
run_guard() {
    LAST_OUTPUT="$(FIRST_LOG_LINE_ROOT="$1" "${GUARD}" 2>&1)"
    LAST_STATUS=$?
}

# assert_fire ROOT DESC NEEDLE... -> non-zero exit AND every NEEDLE appears in
# the output.
assert_fire() {
    local root="$1" desc="$2"
    shift 2
    ASSERTIONS=$((ASSERTIONS + 1))
    run_guard "${root}"
    if [ "${LAST_STATUS}" -eq 0 ]; then
        echo "FAIL: expected non-zero exit for: ${desc} (got 0)"
        echo "${LAST_OUTPUT}" | sed 's/^/  | /'
        FAILED=$((FAILED + 1))
        return
    fi
    local needle
    for needle in "$@"; do
        if ! grep -qF -- "${needle}" <<<"${LAST_OUTPUT}"; then
            echo "FAIL: output for '${desc}' does not name: ${needle}"
            echo "${LAST_OUTPUT}" | sed 's/^/  | /'
            FAILED=$((FAILED + 1))
            return
        fi
    done
    echo "PASS (fire): ${desc}"
}

# assert_silent ROOT DESC [NEEDLE...] -> zero exit AND every NEEDLE appears.
assert_silent() {
    local root="$1" desc="$2"
    shift 2
    ASSERTIONS=$((ASSERTIONS + 1))
    run_guard "${root}"
    if [ "${LAST_STATUS}" -ne 0 ]; then
        echo "FAIL: expected zero exit (silent) for: ${desc} (got ${LAST_STATUS})"
        echo "${LAST_OUTPUT}" | sed 's/^/  | /'
        FAILED=$((FAILED + 1))
        return
    fi
    local needle
    for needle in "$@"; do
        if ! grep -qF -- "${needle}" <<<"${LAST_OUTPUT}"; then
            echo "FAIL: output for '${desc}' does not contain: ${needle}"
            echo "${LAST_OUTPUT}" | sed 's/^/  | /'
            FAILED=$((FAILED + 1))
            return
        fi
    done
    echo "PASS (silent): ${desc}"
}

# --- Rule 1: CONFIG_IN_LOG, failing cases first -----------------------------

fresh v0110-line
put src/main.rs 'fn main() {
    let config = load();
    info!("Loaded configuration: {:?}", config);
}'
assert_fire "${FX}" "the planted v0.11.0 whole-config line is red" \
    "STATUS: FAIL" "CONFIG_IN_LOG: src/main.rs:3: info renders config with Debug"

fresh inline-named
put src/main.rs 'fn main() {
    info!("settings are {config:?}");
}'
assert_fire "${FX}" "an inline {config:?} placeholder is red" "CONFIG_IN_LOG: src/main.rs:2:"

fresh multi-line
put src/main.rs 'fn main() {
    debug!(
        "starting with {:?}",
        settings,
    );
}'
assert_fire "${FX}" "a multi-line debug!( invocation is red" \
    "CONFIG_IN_LOG: src/main.rs:2: debug renders settings with Debug"

fresh pretty-settings
put src/main.rs 'fn main() {
    warn!("effective {:#?}", settings);
}'
assert_fire "${FX}" "{:#?} on settings is red" "CONFIG_IN_LOG: src/main.rs:2: warn renders settings"

fresh field-path
put src/main.rs 'fn main() {
    error!("bad {:?}", self.config);
}'
assert_fire "${FX}" "a field path ending in config is red" \
    "CONFIG_IN_LOG: src/main.rs:2: error renders self.config"

fresh borrowed
put src/main.rs 'fn main() {
    trace!("cfg is {:?}", &cfg);
}'
assert_fire "${FX}" "a borrowed &cfg argument is red" "CONFIG_IN_LOG: src/main.rs:2: trace renders cfg"

fresh print-macros
put src/bin/x.rs 'fn main() {
    println!("{:?}", opt);
    eprintln!("{:?}", args);
}'
assert_fire "${FX}" "println! on opt and eprintln! on args are red" \
    "CONFIG_IN_LOG: src/bin/x.rs:2: println renders opt" \
    "CONFIG_IN_LOG: src/bin/x.rs:3: eprintln renders args"

fresh nested-format
put src/main.rs 'fn main() {
    eprintln!("{}", format!("boot {:?}", config));
}'
assert_fire "${FX}" "format! feeding eprintln! with a whole config is red" \
    "CONFIG_IN_LOG: src/main.rs:2: eprintln renders config"

fresh named-arg
put src/main.rs 'fn main() {
    info!("loaded {c:?}", c = config);
}'
assert_fire "${FX}" "a named argument bound to config and rendered with Debug is red" \
    "CONFIG_IN_LOG: src/main.rs:2:"

fresh explicit-index
put src/main.rs 'fn main() {
    info!("{1} {0:?}", config, addr);
}'
assert_fire "${FX}" "an explicit-index placeholder resolving to config is red" \
    "CONFIG_IN_LOG: src/main.rs:2:"

fresh tracing-sigil
put src/main.rs 'fn main() {
    info!(?config, "loaded");
}'
assert_fire "${FX}" "the tracing ?config field sigil is red" "CONFIG_IN_LOG: src/main.rs:2:"

fresh bin-file
put src/bin/x.rs 'fn main() {
    info!("Loaded configuration: {:?}", config);
}'
assert_fire "${FX}" "the planted line in a src/bin file is red" "CONFIG_IN_LOG: src/bin/x.rs:2:"

fresh setup-file
put src/config/setup.rs 'pub fn run() {
    info!("Loaded configuration: {:?}", config);
}'
assert_fire "${FX}" "the planted line in src/config/setup.rs is red" \
    "CONFIG_IN_LOG: src/config/setup.rs:2:"

# --- PROBE_TARGET_MISSING ---------------------------------------------------

fresh no-main
rm -f "${FX}/src/main.rs"
assert_fire "${FX}" "a missing src/main.rs is PROBE_TARGET_MISSING" \
    "STATUS: PROBE_TARGET_MISSING" "PROBE_TARGET_MISSING: src/main.rs"

fresh empty-bin
rm -f "${FX}/src/bin/x.rs"
assert_fire "${FX}" "an empty src/bin is PROBE_TARGET_MISSING" \
    "STATUS: PROBE_TARGET_MISSING" "PROBE_TARGET_MISSING: src/bin/*.rs"

fresh no-bin-dir
rm -rf "${FX}/src/bin"
assert_fire "${FX}" "an absent src/bin is PROBE_TARGET_MISSING" \
    "PROBE_TARGET_MISSING: src/bin/*.rs"

# --- Rule 1: passing cases --------------------------------------------------

fresh clean
assert_silent "${FX}" "a clean src/main.rs and one src/bin file pass" "STATUS: OK"

fresh display-config
put src/main.rs 'fn main() {
    info!("listening on {}", addr);
    info!("{}", settings_summary(&config));
    info!("loaded {}", config);
}'
assert_silent "${FX}" "Display of config and a summary function call pass" "STATUS: OK"

fresh debug-other
put src/main.rs 'fn main() {
    info!("{} {:?}", config, addr);
    info!("{:?} {}", addr, config);
    warn!("failed to load: {:?}", e);
    info!("shutdown: {outcome:?}");
}'
assert_silent "${FX}" "Debug on a non-config argument passes, even next to config" "STATUS: OK"

fresh escaped-braces
put src/main.rs 'fn main() {
    info!("write {{config:?}} to see it");
}'
assert_silent "${FX}" "an escaped {{config:?}} is literal text and passes" "STATUS: OK"

fresh format-not-logged
put src/main.rs 'fn main() {
    let label = format!("{:?}", config);
    let _ = label;
}'
assert_silent "${FX}" "format! that never feeds a log macro passes" "STATUS: OK"

fresh in-comments
put src/main.rs 'fn main() {
    // info!("Loaded configuration: {:?}", config);
    /* info!("Loaded configuration: {:?}", config); */
    let s = "info!(\"{:?}\", config)";
    let _ = s;
}'
assert_silent "${FX}" "a log line inside a comment or a string literal passes" "STATUS: OK"

fresh cfg-test-module
put src/main.rs 'fn main() {}

#[cfg(test)]
mod tests {
    fn t() {
        info!("Loaded configuration: {:?}", config);
    }
}'
assert_silent "${FX}" "a whole-config line inside #[cfg(test)] mod is ignored" "STATUS: OK"

fresh after-cfg-test
put src/main.rs 'fn main() {}

#[cfg(test)]
mod tests {
    fn t() {}
}

fn later() {
    info!("Loaded configuration: {:?}", config);
}'
assert_fire "${FX}" "code after a #[cfg(test)] module is still probed" \
    "CONFIG_IN_LOG: src/main.rs:9:"

fresh lifetimes-and-chars
put src/main.rs 'fn pick<'"'"'a>(s: &'"'"'a str) -> char {
    let c = '"'"'"'"'"';
    let d = '"'"'('"'"';
    let _ = (c, d);
    info!("listening on {}", s);
    s.chars().next().unwrap_or('"'"')'"'"')
}'
assert_silent "${FX}" "lifetimes and paren/quote char literals do not unbalance the scan" "STATUS: OK"

fresh raw-string
put src/main.rs 'fn main() {
    let t = r#"info!("{:?}", config)"#;
    let _ = t;
    info!("ok {}", 1);
}'
assert_silent "${FX}" "a raw string holding a log line is not a log call" "STATUS: OK"

fresh setup-clean
put src/config/setup.rs 'pub fn run() {
    info!("listening on {}", addr);
}'
assert_silent "${FX}" "a clean src/config/setup.rs passes" "STATUS: OK"

# --- Rule 2: CREDENTIAL_FIELD_DERIVED_DEBUG --------------------------------
#
# A struct in a config or settings source file with a credential-named field
# must not derive Debug, and the crate must hold a manual `impl Debug for` it.

fresh derived-debug
put src/config/x.rs '#[derive(Debug, Clone)]
pub struct ApiKeyConfig {
    pub name: String,
    pub api_key: String,
}'
assert_fire "${FX}" "a credential-named field in a derived-Debug struct is red" \
    "STATUS: FAIL" "CREDENTIAL_FIELD_DERIVED_DEBUG: src/config/x.rs:4: ApiKeyConfig.api_key"

fresh derived-debug-split
put src/config/x.rs '#[derive(Clone)]
#[derive(serde::Serialize, std::fmt::Debug)]
pub struct QueueConfig {
    pub redis_password: Option<String>,
}'
assert_fire "${FX}" "Debug in a second or path-qualified derive is red" \
    "CREDENTIAL_FIELD_DERIVED_DEBUG: src/config/x.rs:4: QueueConfig.redis_password"

fresh derived-debug-crate
put crates/paladin-web/src/config.rs '#[derive(Debug)]
pub struct WebConfig {
    pub llm_api_key: String,
}'
assert_fire "${FX}" "the rule covers crates/*/src/**/config*.rs" \
    "CREDENTIAL_FIELD_DERIVED_DEBUG: crates/paladin-web/src/config.rs:3: WebConfig.llm_api_key"

fresh derived-debug-settings
put crates/paladin-llm/src/provider/settings_loader.rs '#[derive(Debug)]
pub struct S {
    pub secret: String,
}'
assert_fire "${FX}" "the rule covers crates/*/src/**/settings*.rs" \
    "CREDENTIAL_FIELD_DERIVED_DEBUG: crates/paladin-llm/src/provider/settings_loader.rs:3: S.secret"

fresh no-debug-at-all
put src/config/x.rs 'pub struct ApiKeyConfig {
    pub api_key: String,
}'
assert_fire "${FX}" "a credential-named field with no manual Debug impl in the crate is red" \
    "CREDENTIAL_FIELD_DERIVED_DEBUG: src/config/x.rs:2: ApiKeyConfig.api_key"

fresh impl-other-crate
put crates/paladin-web/src/config.rs 'pub struct WebConfig {
    pub minio_secret_key: String,
}'
put crates/paladin-llm/src/lib.rs 'impl std::fmt::Debug for WebConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter<'"'"'_>) -> std::fmt::Result { f.write_str("x") }
}'
assert_fire "${FX}" "a Debug impl in another crate does not count" \
    "CREDENTIAL_FIELD_DERIVED_DEBUG: crates/paladin-web/src/config.rs:2: WebConfig.minio_secret_key"

fresh manual-debug
put src/config/x.rs 'pub struct ApiKeyConfig {
    pub name: String,
    pub api_key: String,
}

impl fmt::Debug for ApiKeyConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'"'"'_>) -> fmt::Result {
        f.debug_struct("ApiKeyConfig").field("name", &self.name).finish_non_exhaustive()
    }
}'
assert_silent "${FX}" "a manual redacting Debug impl and no derive passes" "STATUS: OK"

fresh manual-debug-other-file
put src/config/x.rs 'pub struct ApiKeyConfig {
    pub api_key: String,
}'
put src/config/debug_impls.rs 'impl std::fmt::Debug for ApiKeyConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter<'"'"'_>) -> std::fmt::Result { f.write_str("ApiKeyConfig") }
}'
assert_silent "${FX}" "a manual Debug impl in another file of the same crate passes" "STATUS: OK"

fresh token-budget
put src/config/x.rs '#[derive(Debug, Clone)]
pub struct Budget {
    pub token_budget: u64,
    pub max_tokens: u32,
    pub default_context_tokens: u32,
    pub cache_key_prefix: String,
    pub token_counter: String,
}'
assert_silent "${FX}" "token_budget, max_tokens and the named exclusions with derived Debug pass" \
    "STATUS: OK"

fresh measured-exclusions
put src/config/x.rs '#[derive(Debug, Clone)]
pub struct AuthConfig {
    pub api_keys: Vec<ApiKeyConfig>,
    pub bearer_token: BearerTokenAuthConfig,
    pub auth_token_env: Option<String>,
}'
assert_silent "${FX}" "the three measured exclusions (api_keys, bearer_token, auth_token_env) pass" \
    "STATUS: OK"

fresh not-a-config-file
put src/application/x.rs '#[derive(Debug)]
pub struct Thing {
    pub api_key: String,
}'
assert_silent "${FX}" "a derived-Debug credential field outside config source files is out of scope" \
    "STATUS: OK"

fresh cfg-test-struct
put src/config/x.rs '#[cfg(test)]
mod tests {
    #[derive(Debug)]
    struct Fixture {
        api_key: String,
    }
}'
assert_silent "${FX}" "a struct inside #[cfg(test)] is ignored" "STATUS: OK"

fresh neighbour-derive
put src/config/x.rs '#[derive(Debug, Clone)]
pub struct Plain {
    pub name: String,
}

pub struct Secretive {
    pub api_key: String,
}

impl std::fmt::Debug for Secretive {
    fn fmt(&self, f: &mut std::fmt::Formatter<'"'"'_>) -> std::fmt::Result { f.write_str("Secretive") }
}'
assert_silent "${FX}" "a neighbouring struct's derive is not attributed to the credential struct" \
    "STATUS: OK"

fresh generic-field-types
put src/config/x.rs 'pub struct Keys {
    pub by_name: std::collections::HashMap<String, Vec<String>>,
    pub redis_password: Option<String>,
}

impl std::fmt::Debug for Keys {
    fn fmt(&self, f: &mut std::fmt::Formatter<'"'"'_>) -> std::fmt::Result { f.write_str("Keys") }
}'
assert_silent "${FX}" "generic field types with commas do not hide or invent a field" "STATUS: OK"

fresh no-credential-fields
put src/config/x.rs '#[derive(Debug)]
pub struct Plain {
    pub name: String,
    pub description: String,
}'
assert_silent "${FX}" "a derived-Debug struct with no credential-named field passes" "STATUS: OK"

# --- The real tree ----------------------------------------------------------

ASSERTIONS=$((ASSERTIONS + 1))
REAL_OUTPUT="$("${GUARD}" 2>&1)"
REAL_STATUS=$?
if [ "${REAL_STATUS}" -ne 0 ]; then
    echo "FAIL: the real tree is not clean (status ${REAL_STATUS})"
    echo "${REAL_OUTPUT}" | sed 's/^/  | /'
    FAILED=$((FAILED + 1))
else
    echo "PASS (real tree): $(tail -n 1 <<<"${REAL_OUTPUT}")"
fi

# --- Checksum: this run mutated nothing in the real tree --------------------

ASSERTIONS=$((ASSERTIONS + 1))
AFTER_SUMS="$(real_sums)"
if [ "${BEFORE_SUMS}" != "${AFTER_SUMS}" ]; then
    echo "FAIL: the run changed a tracked file in the real tree"
    FAILED=$((FAILED + 1))
else
    echo "PASS (checksum): the real tree is unchanged by this run"
fi

echo
if [ "${FAILED}" -ne 0 ]; then
    echo "FAILED: ${FAILED} of ${ASSERTIONS} assertion(s) failed"
    exit 1
fi
echo "OK: all ${ASSERTIONS} assertions passed"

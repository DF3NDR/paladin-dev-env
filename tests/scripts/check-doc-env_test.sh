#!/usr/bin/env bash
# check-doc-env_test.sh
#
# Committed regression harness for scripts/check-doc-env.sh (Phase 70, DOCS-11,
# D-08). Same house pattern as check-env-mutation_test.sh: every fixture is built
# under one `mktemp -d` scratch directory removed on exit, and the guard is
# pointed at a fixture through the test-only DOC_ENV_ROOT seam. A fixture tree
# holds README.md, docs/src, src/ (with a small src/config/settings.rs),
# crates/, a Makefile, a workflow and an allowlist.
#
# Failing cases are asserted FIRST ("prove it fails"), then passing cases, then
# the real tree, and last a checksum assertion that this run left the real README.md, guard and
# allowlist untouched.
#
# The fixtures are text only: nothing is compiled and nothing is executed.
#
# Usage:  ./tests/scripts/check-doc-env_test.sh
#         Or via `make test-shell-guards`.
# Exit:   0 if every assertion passes; non-zero otherwise.

# Fixture text quotes shell and Markdown (`$NAME`, backticks) on purpose.
# shellcheck disable=SC2016

set -uo pipefail

WORKSPACE_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
GUARD="${WORKSPACE_ROOT}/scripts/check-doc-env.sh"
ALLOW_REL="scripts/check-doc-env.allowlist"
REAL_FILES=("${WORKSPACE_ROOT}/README.md" "${GUARD}" "${WORKSPACE_ROOT}/${ALLOW_REL}")

if [ ! -f "${GUARD}" ]; then
    echo "ERROR: guard script not found at ${GUARD}" >&2
    exit 1
fi

SCRATCH="$(mktemp -d "${TMPDIR:-/tmp}/check-doc-env-test.XXXXXX")"
cleanup() {
    rm -rf "${SCRATCH}"
}
trap cleanup EXIT

FAILED=0
ASSERTIONS=0

BEFORE_SUM="$(cksum "${REAL_FILES[@]}")"

# put FILE TEXT -> writes TEXT (may span lines) as the content of FILE, relative
# to $FX.
put() {
    mkdir -p "$(dirname "${FX}/$1")"
    printf '%s\n' "$2" >"${FX}/$1"
}

# page TEXT -> the fixture's page under test, docs/src/page.md. The heading is
# line 1, so the first line of TEXT is line 3.
page() {
    put docs/src/page.md "# Page

$1"
}

SETTINGS_RS='pub struct Settings {
    pub llm_type: String,
    pub llm_url: String,
    pub llm_api_key: String,
    pub max_file_size: u64,
}'

# fresh NAME -> a new clean fixture root $FX: one documented name that the code
# reads, the Settings struct and an empty allowlist.
fresh() {
    FX="${SCRATCH}/$1"
    mkdir -p "${FX}/src/config" "${FX}/crates/x/src" "${FX}/docs/src" "${FX}/scripts"
    put README.md '# Fixture

Set `BASE_KNOWN_URL` before starting.'
    put src/lib.rs 'pub const BASE: &str = "BASE_KNOWN_URL";'
    put src/config/settings.rs "${SETTINGS_RS}"
    put crates/x/src/lib.rs 'pub fn shout(s: &str) -> String {
    s.to_uppercase()
}'
    put "${ALLOW_REL}" '# fixture allowlist'
    page 'Nothing to set.'
}

# run_guard ROOT [ARG...] -> sets $LAST_OUTPUT and $LAST_STATUS.
run_guard() {
    local root="$1"
    shift
    LAST_OUTPUT="$(DOC_ENV_ROOT="${root}" "${GUARD}" "$@" 2>&1)"
    LAST_STATUS=$?
}

report_fail() {
    echo "FAIL: $1"
    printf '%s\n' "${LAST_OUTPUT}" | sed 's/^/  | /'
    FAILED=$((FAILED + 1))
}

# assert_exit ROOT DESC CODE [NEEDLE...] -> the exit status is exactly CODE AND
# every NEEDLE appears.
assert_exit() {
    local root="$1" desc="$2" code="$3"
    shift 3
    ASSERTIONS=$((ASSERTIONS + 1))
    run_guard "${root}"
    if [ "${LAST_STATUS}" -ne "${code}" ]; then
        report_fail "expected exit ${code} for: ${desc} (got ${LAST_STATUS})"
        return
    fi
    local needle
    for needle in "$@"; do
        if ! grep -qF -- "${needle}" <<<"${LAST_OUTPUT}"; then
            report_fail "output for '${desc}' does not contain: ${needle}"
            return
        fi
    done
    echo "PASS (exit ${code}): ${desc}"
}

# assert_fire ROOT DESC NEEDLE... -> exit 1 (a finding) and every NEEDLE appears.
assert_fire() {
    local root="$1" desc="$2"
    shift 2
    assert_exit "${root}" "${desc}" 1 "$@"
}

# assert_silent ROOT DESC -> exit 0, an OK line and no finding.
assert_silent() {
    local root="$1" desc="$2"
    assert_exit "${root}" "${desc}" 0 "OK:"
    assert_lacks "${root}" "${desc}: no finding" "UNREAD_ENV"
}

# assert_lacks ROOT DESC NEEDLE -> NEEDLE never appears in the output.
assert_lacks() {
    local root="$1" desc="$2" needle="$3"
    ASSERTIONS=$((ASSERTIONS + 1))
    run_guard "${root}"
    if grep -qF -- "${needle}" <<<"${LAST_OUTPUT}"; then
        report_fail "output for '${desc}' contains: ${needle}"
        return
    fi
    echo "PASS (absent): ${desc}"
}

# fire_case NAME DESC TEXT VAR -> TEXT on the page (first line is line 3) with
# no reader of VAR fires UNREAD_ENV at line 3.
fire_case() {
    fresh "$1"
    page "$3"
    assert_fire "${FX}" "$2" "UNREAD_ENV: docs/src/page.md:3: $4" "FAIL:"
}

# --- Firing: every context a docs name can take --------------------------

fire_case export "export NAME= with no reader" \
    'export APP_NOPE=1' APP_NOPE
fire_case inline "NAME=value command with no reader" \
    'AWS_REGION=us-east-1 cargo run' AWS_REGION
fire_case dash-e "-e NAME= with no reader" \
    '  -e SECRET_NAME=paladin/openai \' SECRET_NAME
fire_case dollar '$NAME with no reader' \
    'echo "$NOPE_VALUE"' NOPE_VALUE
fire_case braces '${NAME} with no reader' \
    'api_key: "${NOPE_VALUE}"' NOPE_VALUE
fire_case env-var 'env::var("NAME") with no reader' \
    'let v = std::env::var("NOPE_VALUE")?;' NOPE_VALUE
fire_case yaml-name "YAML '- name: NAME' with no reader" \
    '  - name: NOPE_VALUE' NOPE_VALUE
fire_case yaml-key "indented NAME: key with no reader" \
    '  OPENAI_API_KEY_FILE: /run/secrets/key' OPENAI_API_KEY_FILE

# --- Firing: backticked names with an environment-style prefix or suffix ---

for name in APP_NOPE PALADIN_NOPE TEST_NOPE OTEL_NOPE RUST_NOPE; do
    fire_case "tick-pre-${name}" "backticked prefix name ${name}" \
        "Set \`${name}\` first." "${name}"
done
for name in X_API_KEY X_URL X_TOKEN X_SECRET X_ENDPOINT X_PASSWORD; do
    fire_case "tick-suf-${name}" "backticked suffix name ${name}" \
        "Set \`${name}\` first." "${name}"
done

fresh readme
put README.md '# Fixture

export APP_NOPE=1'
assert_fire "${FX}" "README.md is scanned" "UNREAD_ENV: README.md:3: APP_NOPE"

# --- Firing: what does not count as a read --------------------------------

fresh comment-only
page 'export APP_NOPE=1'
put src/lib.rs 'pub const BASE: &str = "BASE_KNOWN_URL";
// APP_NOPE and "APP_NOPE" are only named in this comment.
/* "APP_NOPE" */'
assert_fire "${FX}" "a name only in a Rust comment is not read" \
    "UNREAD_ENV: docs/src/page.md:3: APP_NOPE"

fresh longer-literal
page 'export APP_NOPE=1'
put src/lib.rs 'pub const BASE: &str = "BASE_KNOWN_URL";
pub const MSG: &str = "set APP_NOPE to 1";'
assert_fire "${FX}" "a name only inside a longer literal is not read" \
    "UNREAD_ENV: docs/src/page.md:3: APP_NOPE"

fresh script-comment
page 'export APP_NOPE=1'
put scripts/run.sh '# reads ${APP_NOPE}'
assert_fire "${FX}" "a name only in a script comment is not read" \
    "UNREAD_ENV: docs/src/page.md:3: APP_NOPE"

# --- Firing: the allowlist ------------------------------------------------

fresh allow-other-file
page 'export MY_TOKEN=1'
put "${ALLOW_REL}" 'docs/src/page.md|MY_TOKEN|reader-chosen name in sample code'
put docs/src/other.md 'export MY_TOKEN=1'
assert_fire "${FX}" "an entry silences its file only" \
    "UNREAD_ENV: docs/src/other.md:1: MY_TOKEN"
assert_lacks "${FX}" "the allowlisted file is silent" "docs/src/page.md:3"

fresh allow-no-reason
page 'export MY_TOKEN=1'
put "${ALLOW_REL}" 'docs/src/page.md|MY_TOKEN|  '
assert_fire "${FX}" "an entry with no reason fails and exempts nothing" \
    "ALLOW_NO_REASON" "UNREAD_ENV: docs/src/page.md:3: MY_TOKEN"

fresh allow-malformed
put "${ALLOW_REL}" 'docs/src/page.md MY_TOKEN no separators'
assert_fire "${FX}" "an entry of the wrong shape fails" "ALLOW_MALFORMED"

fresh allow-stale
put "${ALLOW_REL}" 'docs/src/page.md|MY_TOKEN|reader-chosen name in sample code'
assert_fire "${FX}" "an entry that exempts nothing is stale" \
    "STALE_ALLOW" "docs/src/page.md|MY_TOKEN"

# --- Firing: a test literal is not a product read --------------------------

fresh test-only
page 'export T_ONLY_URL=1'
put tests/t.rs 'const A: &str = "T_ONLY_URL";'
assert_fire "${FX}" "a name only tests/ reads is unread" \
    "UNREAD_ENV: docs/src/page.md:3: T_ONLY_URL"

fresh test-only-crate
page 'export T_ONLY_URL=1'
put crates/x/tests/t.rs 'const A: &str = "T_ONLY_URL";'
assert_fire "${FX}" "a name only crates/x/tests/ reads is unread" \
    "UNREAD_ENV: docs/src/page.md:3: T_ONLY_URL"

fresh test-unprefixed
page 'export X_URL=1'
put src/lib.rs 'pub const BASE: &str = "BASE_KNOWN_URL";
pub const A: &str = "APP_X_URL";'
put tests/t.rs 'const B: &str = "X_URL";'
assert_fire "${FX}" "a product read of APP_X_URL does not satisfy X_URL" \
    "UNREAD_ENV: docs/src/page.md:3: X_URL"

fresh test-allow-other-file
page 'export T_ONLY_URL=1'
put docs/src/other.md 'export T_ONLY_URL=1'
put tests/t.rs 'const A: &str = "T_ONLY_URL";'
put "${ALLOW_REL}" 'docs/src/page.md|T_ONLY_URL|read only by tests/t.rs, which the page says to run'
assert_fire "${FX}" "an entry for a test-only name silences its file only" \
    "UNREAD_ENV: docs/src/other.md:1: T_ONLY_URL"
assert_lacks "${FX}" "the allowlisted file is silent for the test-only name" "docs/src/page.md:3"
assert_lacks "${FX}" "the entry for a test-only name is not stale" "STALE_ALLOW"

# --- Firing: the flat APP_* list -------------------------------------------

fresh flat-stale
put src/config/settings.rs 'pub struct Settings {
    pub llm_type: String,
    pub llm_url: String,
    pub max_file_size: u64,
}'
assert_fire "${FX}" "a flat key with no pub field in Settings fails" \
    "FLAT_KEYS_STALE" "APP_LLM_API_KEY"

# --- The gate never passes on nothing --------------------------------------

fresh zero-files
rm -rf "${FX}/README.md" "${FX}/docs"
assert_exit "${FX}" "no docs file" 2 "ZERO_FILES"

fresh zero-names
put README.md '# Fixture'
page 'Nothing to set.'
assert_exit "${FX}" "no name parsed from the docs" 2 "ZERO_NAMES"

fresh zero-reads
put src/lib.rs 'pub fn f() {}'
put src/config/settings.rs "${SETTINGS_RS}"
assert_exit "${FX}" "no name read by the code" 2 "ZERO_READS"

fresh zero-product-reads
put src/lib.rs 'pub fn f() {}'
put tests/t.rs 'const A: &str = "BASE_KNOWN_URL";'
assert_exit "${FX}" "names read only under tests/" 2 "ZERO_READS"

fresh bad-utf8
printf '\xff\xfe export APP_NOPE=1\n' >"${FX}/docs/src/bad.md"
assert_exit "${FX}" "a docs file that is not UTF-8" 2 \
    "UNREADABLE_FILE" "docs/src/bad.md"

fresh bad-utf8-test
mkdir -p "${FX}/tests"
printf '\xff\xfe const A: &str = "X_URL";\n' >"${FX}/tests/bad.rs"
assert_exit "${FX}" "a tests/ Rust file that is not UTF-8" 2 \
    "UNREADABLE_FILE" "tests/bad.rs"

fresh argument
ASSERTIONS=$((ASSERTIONS + 1))
run_guard "${FX}" --root
if [ "${LAST_STATUS}" -eq 2 ]; then
    echo "PASS (exit 2): an argument is a usage error"
else
    report_fail "expected exit 2 for an argument (got ${LAST_STATUS})"
fi

# --- The output never carries a value --------------------------------------

fresh no-value
page 'export APP_NOPE=marker-value'
put "${ALLOW_REL}" 'docs/src/page.md marker-value'
assert_fire "${FX}" "a firing case names the variable" "APP_NOPE"
assert_lacks "${FX}" "the output carries no value" "marker-value"

# --- A failure says how to fix or excuse it (T-70-20) ------------------------
# One FIX line per kind of failure present, and none for a kind that is absent.

fresh fix-unread
page 'export APP_NOPE=1'
assert_fire "${FX}" "an unread name says how to fix and how to excuse it" \
    "FIX (UNREAD_ENV):" "remove the name from the page" \
    "${ALLOW_REL}" "<path>|<NAME>|<reason>"
assert_lacks "${FX}" "no advice for a failure that is absent" "FIX (STALE_ALLOW)"

fresh fix-stale
put "${ALLOW_REL}" 'docs/src/page.md|GONE_TOKEN|was in sample code'
assert_fire "${FX}" "a stale entry says to delete it" \
    "FIX (STALE_ALLOW):" "delete the entry"
assert_lacks "${FX}" "a stale entry alone gives no unread-name advice" "FIX (UNREAD_ENV)"

fresh fix-no-reason
page 'export MY_TOKEN=1'
put "${ALLOW_REL}" 'docs/src/page.md|MY_TOKEN|'
assert_fire "${FX}" "an entry with no reason says what the reason must state" \
    "FIX (ALLOW_NO_REASON):" "why the name is not a Paladin setting"

fresh fix-malformed
put "${ALLOW_REL}" 'docs/src/page.md MY_TOKEN'
assert_fire "${FX}" "a malformed entry says the shape to use" \
    "FIX (ALLOW_MALFORMED):" "<path>|<NAME>|<reason>"

fresh fix-flat
put src/config/settings.rs 'pub struct Settings {
    pub llm_type: String,
    pub llm_url: String,
    pub max_file_size: u64,
}'
assert_fire "${FX}" "a stale flat key says where the list is" \
    "FIX (FLAT_KEYS_STALE):" "FLAT_KEYS in scripts/check-doc-env.sh"

fresh fix-clean
assert_lacks "${FX}" "a passing run prints no advice" "FIX ("

# --- Silent: a clean tree and each way of reading ---------------------------

fresh clean
assert_silent "${FX}" "a clean tree passes"

fresh not-env-style
page 'The `MAX_RETRIES` constant and `HTTP_429` status. The `APP_` prefix.'
assert_silent "${FX}" "backticked constants and status codes are not names"

fresh read-literal
page 'export APP_NOPE=1
export RAW_ONE_URL=1
export MACRO_ONE_URL=1'
put src/lib.rs 'pub const BASE: &str = "BASE_KNOWN_URL";
pub const A: &str = "APP_NOPE";
pub const B: &str = r#"RAW_ONE_URL"#;
pub const C: &str = env!("MACRO_ONE_URL");'
assert_silent "${FX}" "a name that is the whole of a string literal is read"

fresh read-dirs
page 'export B_URL=1 C_URL=1 D_URL=1'
put examples/e.rs 'const B: &str = "B_URL";'
put benches/b.rs 'const C: &str = "C_URL";'
put crates/x/src/lib.rs 'const D: &str = "D_URL";'
assert_silent "${FX}" "examples, benches and crates/x/src count as code"

fresh testing-guide
put docs/src/contributing/testing-guide.md 'export T_ONLY_URL=1'
put tests/t.rs 'const A: &str = "T_ONLY_URL";'
assert_silent "${FX}" "the testing guide may name a test-only variable"

fresh read-both
page 'export BOTH_URL=1'
put docs/src/contributing/testing-guide.md 'export BOTH_URL=1'
put src/lib.rs 'pub const BASE: &str = "BASE_KNOWN_URL";
pub const A: &str = "BOTH_URL";'
put tests/t.rs 'const B: &str = "BOTH_URL";'
assert_silent "${FX}" "a name read by both src/ and tests/ passes on any page"

fresh read-shell
page 'export A_URL=1
export B_URL=1
export C_URL=1
export D_URL=1
export E_TOKEN=1
export F_URL=1
export G_URL=1
export H_URL=1'
put scripts/run.sh 'curl "$A_URL"'
put docker/compose.yml 'image: ${B_URL:-none}'
put Makefile 'target:
	echo $(C_URL)'
put k8s/app.yaml 'value: ${D_URL}'
put .github/workflows/ci.yml '  token: ${{ secrets.E_TOKEN }}'
put Dockerfile 'RUN echo ${F_URL}'
put Dockerfile.server 'RUN echo $G_URL'
put docker/redis/Dockerfile 'RUN echo $H_URL'
assert_silent "${FX}" 'a name read as $NAME, ${NAME}, $(NAME) or secrets.NAME'

fresh flat-keys
page 'export APP_LLM_TYPE=a APP_LLM_URL=b APP_LLM_API_KEY=c APP_MAX_FILE_SIZE=1'
assert_silent "${FX}" "the flat APP_* names of Settings are read"

fresh shell-locals
page 'STAGE=dev
DIR="/backup/$(date +%Y)"
START_NS=$(date +%s%N)
for COLLECTION in a b; do echo "$COLLECTION"; done
while read -r LINE_NO REST; do echo "$LINE_NO $REST"; done
echo "$STAGE ${DIR} $START_NS"
IFS=,
echo "$PATH $HOME $PWD $USER ${IFS}"'
assert_silent "${FX}" "shell locals and POSIX names are not environment variables"

fresh console-prompt
page '$ BIN=target/release/demo
$ START_NS=$(date +%s%N)
$ "$BIN" && echo "$START_NS"'
assert_silent "${FX}" "a local assigned behind a console prompt is a local"

fresh rust-bound
page 'async fn run<F>(f: F)
where
    F: Fn() -> u32,
{}'
assert_silent "${FX}" "a one-letter indented key is a Rust bound, not a name"

fresh local-exported
page 'STAGE=dev
export STAGE'
assert_fire "${FX}" "an exported name is not a shell local" "STAGE"

fresh local-suffix
page 'OPENAI_API_KEY=sk-x
PALADIN_NOPE=1'
assert_fire "${FX}" "an env-style prefix or suffix is never a shell local" \
    "UNREAD_ENV: docs/src/page.md:3: OPENAI_API_KEY" \
    "UNREAD_ENV: docs/src/page.md:4: PALADIN_NOPE"

fresh allow-match
page 'export MY_TOKEN=1'
put "${ALLOW_REL}" 'docs/src/page.md|MY_TOKEN|reader-chosen name in sample code'
assert_silent "${FX}" "a matching entry silences the name in that file"

# --- The real tree ----------------------------------------------------------

assert_silent "${WORKSPACE_ROOT}" "the real tree and its allowlist pass"

ASSERTIONS=$((ASSERTIONS + 1))
AFTER_SUM="$(cksum "${REAL_FILES[@]}")"
if [ "${BEFORE_SUM}" != "${AFTER_SUM}" ]; then
    echo "FAIL: the run changed README.md, the guard or its allowlist"
    FAILED=$((FAILED + 1))
else
    echo "PASS (checksum): README.md, the guard and its allowlist are unchanged by this run"
fi

echo
if [ "${FAILED}" -ne 0 ]; then
    echo "FAILED: ${FAILED} of ${ASSERTIONS} assertion(s) failed"
    exit 1
fi
echo "OK: all ${ASSERTIONS} assertions passed"

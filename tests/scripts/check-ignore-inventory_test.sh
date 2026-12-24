#!/usr/bin/env bash
# check-ignore-inventory_test.sh
#
# Committed regression harness for scripts/check-ignore-inventory.sh (Phase 70,
# DOCS-09, D-09). Same house pattern as check-env-mutation_test.sh: every fixture
# is built under one `mktemp -d` scratch directory removed on exit, and the guard
# is pointed at a fixture through the test-only IGNORE_INVENTORY_ROOT seam. A
# fixture tree holds crates/, src/, tests/ and a small
# docs/src/contributing/testing-guide.md.
#
# Failing cases are asserted FIRST ("prove it fails"), then passing cases, then
# the real tree, and last a checksum assertion that this run left the real
# testing guide untouched.
#
# The fixtures are Rust text only: nothing is compiled and no test is run.
#
# Usage:  ./tests/scripts/check-ignore-inventory_test.sh
#         Or via `make test-shell-guards`.
# Exit:   0 if every assertion passes; non-zero otherwise.

# Fixture text quotes Rust and Markdown (backticks, `$name`) on purpose.
# shellcheck disable=SC2016

set -uo pipefail

WORKSPACE_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
GUARD="${WORKSPACE_ROOT}/scripts/check-ignore-inventory.sh"
REAL_GUIDE="${WORKSPACE_ROOT}/docs/src/contributing/testing-guide.md"
GUIDE_REL="docs/src/contributing/testing-guide.md"
BEGIN='<!-- BEGIN IGNORE INVENTORY -->'
END='<!-- END IGNORE INVENTORY -->'

if [ ! -f "${GUARD}" ]; then
    echo "ERROR: guard script not found at ${GUARD}" >&2
    exit 1
fi

SCRATCH="$(mktemp -d "${TMPDIR:-/tmp}/check-ignore-inventory-test.XXXXXX")"
cleanup() {
    rm -rf "${SCRATCH}"
}
trap cleanup EXIT

FAILED=0
ASSERTIONS=0

BEFORE_SUM="$(cksum "${REAL_GUIDE}")"

# put FILE TEXT -> writes TEXT (may span lines) as the content of FILE, relative
# to $FX.
put() {
    mkdir -p "$(dirname "${FX}/$1")"
    printf '%s\n' "$2" >"${FX}/$1"
}

# guide ROW... -> writes the fixture guide with one table holding ROW... between
# the markers.
guide() {
    mkdir -p "$(dirname "${FX}/${GUIDE_REL}")"
    {
        printf '%s\n' '# Testing' '' '## Ignored tests' '' "${BEGIN}" '' \
            '| File | Test | Needs |' '|------|------|-------|'
        if [ "$#" -gt 0 ]; then
            printf '%s\n' "$@"
        fi
        printf '%s\n' '' "${END}"
    } >"${FX}/${GUIDE_REL}"
}

# row FILE TEST [NEEDS] -> one inventory table row.
row() {
    printf '| `%s` | `%s` | %s |' "$1" "$2" "${3-network}"
}

BASE_ROW="$(row tests/base.rs base_ignored)"

# fresh NAME -> a new fixture root $FX holding crates/, src/, tests/, one clean
# file in src/ and crates/, one ignored test in tests/base.rs and a guide that
# lists exactly that test.
fresh() {
    FX="${SCRATCH}/$1"
    mkdir -p "${FX}/src" "${FX}/tests" "${FX}/crates/x/src"
    put src/lib.rs 'pub fn answer() -> u32 {
    42
}'
    put crates/x/src/lib.rs 'pub fn shout(s: &str) -> String {
    s.to_uppercase()
}'
    put tests/base.rs '#[test]
#[ignore]
fn base_ignored() {}'
    guide "${BASE_ROW}"
}

# run_guard ROOT [ARG...] -> sets $LAST_OUTPUT and $LAST_STATUS.
run_guard() {
    local root="$1"
    shift
    LAST_OUTPUT="$(IGNORE_INVENTORY_ROOT="${root}" "${GUARD}" "$@" 2>&1)"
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

# assert_lacks ROOT DESC NEEDLE -> NEEDLE never appears in the output.
assert_lacks() {
    local root="$1" desc="$2" needle="$3"
    ASSERTIONS=$((ASSERTIONS + 1))
    run_guard "${root}"
    if grep -qF -- "${needle}" <<<"${LAST_OUTPUT}"; then
        report_fail "output for '${desc}' must not contain: ${needle}"
        return
    fi
    echo "PASS (absent): ${desc}"
}

# assert_line_count ROOT DESC PREFIX COUNT -> exactly COUNT output lines hold
# PREFIX.
assert_line_count() {
    local root="$1" desc="$2" prefix="$3" count="$4"
    ASSERTIONS=$((ASSERTIONS + 1))
    run_guard "${root}"
    local got
    got="$(grep -cF -- "${prefix}" <<<"${LAST_OUTPUT}")"
    if [ "${got}" -ne "${count}" ]; then
        report_fail "'${desc}' wanted ${count} line(s) with '${prefix}', got ${got}"
        return
    fi
    echo "PASS (count ${count}): ${desc}"
}

# --- MISSING_ROW: an ignored test with no row --------------------------------

fresh missing-row
put tests/a.rs '#[test]
#[ignore]
fn needs_key() {}'
assert_fire "${FX}" "an ignored test with no row is MISSING_ROW with a paste-ready row" \
    'FAIL: MISSING_ROW: tests/a.rs:2:' '| `tests/a.rs` | `needs_key` |'
assert_line_count "${FX}" "only the unlisted test is reported" 'FAIL: MISSING_ROW:' 1

# --- STALE_ROW: a row that no longer matches an ignored test -----------------

fresh stale-not-ignored
put tests/a.rs '#[test]
fn runs_by_default() {}'
guide "${BASE_ROW}" "$(row tests/a.rs runs_by_default)"
assert_fire "${FX}" "a row whose test exists but is not ignored is STALE_ROW" \
    'FAIL: STALE_ROW:' 'tests/a.rs' 'runs_by_default'

fresh stale-no-test
guide "${BASE_ROW}" "$(row tests/base.rs was_renamed)"
assert_fire "${FX}" "a row whose test does not exist is STALE_ROW" \
    'FAIL: STALE_ROW:' 'was_renamed'

fresh stale-no-file
guide "${BASE_ROW}" "$(row tests/deleted.rs base_ignored)"
assert_fire "${FX}" "a row whose file does not exist is STALE_ROW" \
    'FAIL: STALE_ROW:' 'tests/deleted.rs' 'file does not exist'

# --- DUPLICATE_ROW and EMPTY_NEEDS -------------------------------------------

fresh duplicate-row
guide "${BASE_ROW}" "${BASE_ROW}"
assert_fire "${FX}" "the same (file, fn) listed twice is DUPLICATE_ROW" \
    'FAIL: DUPLICATE_ROW:' 'base_ignored'

fresh duplicate-across-tables
put "${GUIDE_REL}" "${BEGIN}
| File | Test | Needs |
|------|------|-------|
${BASE_ROW}

### Another group

| File | Test | Needs |
|------|------|-------|
${BASE_ROW}
${END}"
assert_fire "${FX}" "a row repeated in a second table of the region is DUPLICATE_ROW" \
    'FAIL: DUPLICATE_ROW:' 'base_ignored'

fresh empty-needs
guide "$(row tests/base.rs base_ignored '')"
assert_fire "${FX}" "a row with an empty Needs cell is EMPTY_NEEDS" \
    'FAIL: EMPTY_NEEDS:' 'base_ignored'

fresh no-needs-cell
guide '| `tests/base.rs` | `base_ignored` |'
assert_fire "${FX}" "a row with no Needs cell at all is EMPTY_NEEDS" \
    'FAIL: EMPTY_NEEDS:' 'base_ignored'

# --- Every attribute shape is seen -------------------------------------------

fresh two-line-attribute
put tests/a.rs '#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "a long reason that wraps -- \
            onto a second line"]
async fn wrapped_reason() {}'
assert_fire "${FX}" "a two-line ignore attribute is seen" \
    '| `tests/a.rs` | `wrapped_reason` |'

fresh ignore-before-test
put tests/a.rs '#[ignore = "before the test attribute"]
/// A doc comment between the two.
#[test]
pub(crate) fn ordered_first() {}'
assert_fire "${FX}" "an ignore before the test attribute is seen" \
    '| `tests/a.rs` | `ordered_first` |'

fresh cfg-attr-ignore
put tests/a.rs '#[test]
#[cfg_attr(not(all(unix, feature = "x")), ignore = "unix only")]
fn conditionally_ignored() {}'
assert_fire "${FX}" "cfg_attr(<cfg>, ignore) is seen" \
    '| `tests/a.rs` | `conditionally_ignored` |'

fresh inner-attribute
put tests/a.rs '#[test]
fn inner_attribute() {
    #![ignore]
    let _closure = || { 1 };
}'
assert_fire "${FX}" "an inner #![ignore] names the enclosing fn" \
    '| `tests/a.rs` | `inner_attribute` |'

fresh crates-and-src
put crates/x/src/lib.rs '#[cfg(test)]
mod tests {
    #[test]
    #[ignore]
    fn inside_a_crate() {}
}'
put src/lib.rs '#[test]
#[ignore]
fn inside_src() {}'
assert_fire "${FX}" "ignored tests under crates/ and src/ are seen" \
    '| `crates/x/src/lib.rs` | `inside_a_crate` |' '| `src/lib.rs` | `inside_src` |'

# --- The macro template and its invocations ----------------------------------

TEMPLATE='#[macro_export]
macro_rules! integration_test {
    ($test_name:ident, $test_body:expr) => {
        #[tokio::test]
        #[ignore] // Ignore by default
        async fn $test_name() {
            $test_body.await;
        }
    };
}'

fresh macro-invocation-unlisted
put tests/mod.rs "${TEMPLATE}"
put tests/a.rs 'crate::integration_test!(generated_by_macro, async {});'
assert_fire "${FX}" "an integration_test! invocation is an ignored test of that name" \
    '| `tests/a.rs` | `generated_by_macro` |'
assert_lacks "${FX}" "the template itself is never asked for as a row" '$test_name'

fresh macro-invocation-unreadable
put tests/mod.rs "${TEMPLATE}"
put tests/a.rs 'integration_test!($other, async {});'
assert_fire "${FX}" "an invocation whose test name cannot be read is not dropped" \
    'FAIL: UNATTACHED_IGNORE: tests/a.rs:1:'

# --- An ignore attribute that names no test is never dropped silently --------

fresh unattached
put tests/a.rs '#[ignore]
mod not_a_test {
    #[test]
    fn inner() {}
}'
assert_fire "${FX}" "an ignore attribute not followed by a fn is UNATTACHED_IGNORE" \
    'FAIL: UNATTACHED_IGNORE: tests/a.rs:1:'

fresh ambiguous
put tests/a.rs 'mod one {
    #[test]
    #[ignore]
    fn same_name() {}
}
mod two {
    #[test]
    #[ignore]
    fn same_name() {}
}'
guide "${BASE_ROW}" "$(row tests/a.rs same_name)"
assert_fire "${FX}" "two ignored tests of one name in one file are AMBIGUOUS_TEST" \
    'FAIL: AMBIGUOUS_TEST:' 'same_name'

# --- Rows outside the markers do not count -----------------------------------

fresh row-outside-markers
put tests/a.rs '#[test]
#[ignore]
fn listed_outside() {}'
guide "${BASE_ROW}"
printf '%s\n' "$(row tests/a.rs listed_outside)" >>"${FX}/${GUIDE_REL}"
assert_fire "${FX}" "a row after the END marker does not list the test" \
    '| `tests/a.rs` | `listed_outside` |'

# --- Named failures on an empty or unreadable scan (exit 2) ------------------

fresh zero-files
rm -rf "${FX}/src" "${FX}/tests" "${FX}/crates"
mkdir -p "${FX}/src" "${FX}/tests" "${FX}/crates"
assert_exit "${FX}" "no .rs file is ZERO_FILES" 2 'FAIL: ZERO_FILES:'

fresh zero-ignored
put tests/base.rs '#[test]
fn base_runs() {}'
guide
assert_exit "${FX}" "files but no ignored test is ZERO_IGNORED" 2 'FAIL: ZERO_IGNORED:'

fresh no-guide
rm "${FX}/${GUIDE_REL}"
assert_exit "${FX}" "an absent guide is MARKER_ERROR" 2 'FAIL: MARKER_ERROR:'

fresh no-markers
put "${GUIDE_REL}" '# Testing

No inventory here.'
assert_exit "${FX}" "missing markers are MARKER_ERROR" 2 'FAIL: MARKER_ERROR:'

fresh no-end-marker
put "${GUIDE_REL}" "${BEGIN}
${BASE_ROW}"
assert_exit "${FX}" "a missing END marker is MARKER_ERROR" 2 'FAIL: MARKER_ERROR:'

fresh repeated-markers
printf '%s\n' "${BEGIN}" "${END}" >>"${FX}/${GUIDE_REL}"
assert_exit "${FX}" "repeated markers are MARKER_ERROR" 2 'FAIL: MARKER_ERROR:'

fresh reversed-markers
put "${GUIDE_REL}" "${END}
${BASE_ROW}
${BEGIN}"
assert_exit "${FX}" "an END marker before the BEGIN marker is MARKER_ERROR" 2 'FAIL: MARKER_ERROR:'

fresh undecodable
printf '\377\376 not utf-8\n' >"${FX}/tests/bad.rs"
assert_exit "${FX}" "an undecodable .rs file is UNREADABLE_FILE" 2 \
    'FAIL: UNREADABLE_FILE: tests/bad.rs:'

ASSERTIONS=$((ASSERTIONS + 1))
fresh argument
run_guard "${FX}" --fix
if [ "${LAST_STATUS}" -eq 2 ] && grep -qF 'unknown argument' <<<"${LAST_OUTPUT}"; then
    echo "PASS (exit 2): an argument is a usage error"
else
    report_fail "an argument must be a usage error (got ${LAST_STATUS})"
fi

# --- Passing cases -----------------------------------------------------------

fresh not-a-test
put tests/a.rs '// #[ignore] in a line comment
/* #[ignore]
   fn in_a_block_comment() {} */
/// ```
/// #[ignore]
/// fn in_a_doc_comment() {}
/// ```
#[test]
fn strings() {
    let a = "#[ignore] fn in_a_string() {}";
    let b = r#"
    #[ignore]
    fn in_a_raw_string() {}
    "#;
    let quote = '"'"'"'"'"';
    let c = "#[ignore] fn after_a_quote_char() {}";
    let _ = (a, b, quote, c);
}
#[cfg_attr(windows, should_panic)]
#[cfg_attr(ignore, allow(dead_code))]
fn not_ignored_either() {}'
assert_exit "${FX}" "#[ignore] in comments, strings and a cfg predicate is not a test" 0 \
    'OK: 1 ignored test(s) in 1 file(s), 0 macro template(s)'

fresh agreement
put tests/a.rs '#[test]
#[ignore]
fn first() {}

#[test]
#[ignore]
fn second() {}'
put tests/mod.rs "${TEMPLATE}"
put tests/b.rs 'integration_test!(third, async {});'
guide "${BASE_ROW}" "$(row tests/a.rs first 'OPENAI_API_KEY')" "$(row tests/a.rs second)" \
    "$(row tests/b.rs third)"
assert_exit "${FX}" "rows and sources in agreement pass with the counts" 0 \
    'OK: 4 ignored test(s) in 3 file(s), 1 macro template(s), 0 findings'
assert_line_count "${FX}" "a clean run prints one OK line" 'OK:' 1
assert_line_count "${FX}" "a clean run prints nothing else" '' 1

# --- The real tree and its inventory agree -----------------------------------

assert_exit "${WORKSPACE_ROOT}" "the real testing guide lists exactly the ignored tests" 0 \
    'OK: ' '0 findings'

# --- Checksum: this run left the real testing guide alone --------------------

ASSERTIONS=$((ASSERTIONS + 1))
AFTER_SUM="$(cksum "${REAL_GUIDE}")"
if [ "${BEFORE_SUM}" != "${AFTER_SUM}" ]; then
    echo "FAIL: the run changed the real testing guide"
    FAILED=$((FAILED + 1))
else
    echo "PASS (checksum): the real testing guide is unchanged by this run"
fi

echo
if [ "${FAILED}" -ne 0 ]; then
    echo "FAILED: ${FAILED} of ${ASSERTIONS} assertion(s) failed"
    exit 1
fi
echo "OK: all ${ASSERTIONS} assertions passed"

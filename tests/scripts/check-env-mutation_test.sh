#!/usr/bin/env bash
# check-env-mutation_test.sh
#
# Committed regression harness for scripts/check-env-mutation.sh (Phase 69,
# HYG-07, D-10). Same house pattern as check-first-log-line_test.sh: every
# fixture is built under one `mktemp -d` scratch directory removed on exit, and
# the guard is pointed at a fixture through the test-only ENV_MUTATION_ROOT
# seam. The allowlist is read from <root>/scripts/check-env-mutation.allowlist,
# so a fixture plants its own.
#
# Failing cases are asserted FIRST ("prove it fails"), then passing cases, then
# the allowlist cases, and last a checksum assertion that this run mutated
# nothing. After the fixture cases it also runs the guard against the real tree
# and asserts STATUS: OK (plan 69-16, once the conversion and the allowlist were
# complete).
#
# The fixtures set no real environment variable and hold no credential. The
# value strings below are inert labels; one case asserts the guard never
# prints the value of a planted call.
#
# Usage:  ./tests/scripts/check-env-mutation_test.sh
#         Or via `make test-shell-guards`.
# Exit:   0 if every assertion passes; non-zero otherwise.

set -uo pipefail

WORKSPACE_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
GUARD="${WORKSPACE_ROOT}/scripts/check-env-mutation.sh"

if [ ! -f "${GUARD}" ]; then
    echo "ERROR: guard script not found at ${GUARD}" >&2
    exit 1
fi

SCRATCH="$(mktemp -d "${TMPDIR:-/tmp}/check-env-mutation-test.XXXXXX")"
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

# fresh NAME -> a new fixture root SCRATCH/NAME holding src/, tests/ and
# crates/x/src/, each with one clean .rs file; $FX is set to it.
fresh() {
    FX="${SCRATCH}/$1"
    mkdir -p "${FX}/src" "${FX}/tests" "${FX}/crates/x/src"
    printf '%s\n' \
        'pub fn answer() -> u32 {' \
        '    42' \
        '}' >"${FX}/src/lib.rs"
    printf '%s\n' \
        '#[test]' \
        'fn answers() {' \
        '    assert_eq!(1 + 1, 2);' \
        '}' >"${FX}/tests/clean.rs"
    printf '%s\n' \
        'pub fn shout(s: &str) -> String {' \
        '    s.to_uppercase()' \
        '}' >"${FX}/crates/x/src/lib.rs"
}

# put FILE TEXT -> writes TEXT (may span lines) as the content of FILE, relative
# to $FX.
put() {
    mkdir -p "$(dirname "${FX}/$1")"
    printf '%s\n' "$2" >"${FX}/$1"
}

# run_guard ROOT -> sets $LAST_OUTPUT and $LAST_STATUS.
run_guard() {
    LAST_OUTPUT="$(ENV_MUTATION_ROOT="$1" "${GUARD}" 2>&1)"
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

# assert_exit ROOT DESC CODE [NEEDLE...] -> the exit status is exactly CODE AND
# every NEEDLE appears.
assert_exit() {
    local root="$1" desc="$2" code="$3"
    shift 3
    ASSERTIONS=$((ASSERTIONS + 1))
    run_guard "${root}"
    if [ "${LAST_STATUS}" -ne "${code}" ]; then
        echo "FAIL: expected exit ${code} for: ${desc} (got ${LAST_STATUS})"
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
    echo "PASS (exit ${code}): ${desc}"
}

# assert_output_lacks ROOT DESC NEEDLE -> NEEDLE never appears in the output.
assert_output_lacks() {
    local root="$1" desc="$2" needle="$3"
    ASSERTIONS=$((ASSERTIONS + 1))
    run_guard "${root}"
    if grep -qF -- "${needle}" <<<"${LAST_OUTPUT}"; then
        echo "FAIL: output for '${desc}' leaks: ${needle}"
        echo "${LAST_OUTPUT}" | sed 's/^/  | /'
        FAILED=$((FAILED + 1))
        return
    fi
    echo "PASS (no leak): ${desc}"
}

# assert_line_count ROOT DESC PREFIX COUNT -> exactly COUNT output lines start
# with PREFIX.
assert_line_count() {
    local root="$1" desc="$2" prefix="$3" count="$4"
    ASSERTIONS=$((ASSERTIONS + 1))
    run_guard "${root}"
    local got
    got="$(grep -cF -- "${prefix}" <<<"${LAST_OUTPUT}")"
    if [ "${got}" -ne "${count}" ]; then
        echo "FAIL: '${desc}' wanted ${count} line(s) with '${prefix}', got ${got}"
        echo "${LAST_OUTPUT}" | sed 's/^/  | /'
        FAILED=$((FAILED + 1))
        return
    fi
    echo "PASS (count ${count}): ${desc}"
}

# --- ENV_MUTATION: failing cases first --------------------------------------

fresh plain-set-var
put src/a.rs 'pub fn boot() {
    unsafe { std::env::set_var("X", "1") };
}'
assert_fire "${FX}" "a plain set_var call in src/ is red" \
    "STATUS: FAIL" "FAIL: ENV_MUTATION: src/a.rs:2:"

fresh remove-var-tests
put tests/b.rs 'fn clear() {
    unsafe {
        std::env::remove_var("X");
    }
}'
assert_fire "${FX}" "a remove_var call in tests/ is red" \
    "STATUS: FAIL" "FAIL: ENV_MUTATION: tests/b.rs:3:"

fresh cfg-test-module
put src/a.rs 'pub fn boot() {}

#[cfg(test)]
mod tests {
    #[test]
    fn t() {
        unsafe { std::env::set_var("X", "1") };
    }
}'
assert_fire "${FX}" "a set_var inside a #[cfg(test)] module is red" \
    "FAIL: ENV_MUTATION: src/a.rs:7:"

fresh multi-line
put src/a.rs 'pub fn boot() {
    unsafe {
        std::env::set_var(
            "X",
            "1",
        );
    }
}'
assert_fire "${FX}" "a call split across lines is red at the identifier" \
    "FAIL: ENV_MUTATION: src/a.rs:3:"

fresh use-alias
put src/a.rs 'use std::env::set_var as sv;

pub fn boot() {
    unsafe { sv("X", "1") };
}'
assert_fire "${FX}" "a use import of set_var with an alias is red" \
    "FAIL: ENV_MUTATION: src/a.rs:1:"

fresh macro-body
put src/a.rs 'macro_rules! plant {
    ($k:expr, $v:expr) => {
        unsafe { std::env::set_var($k, $v) }
    };
}'
assert_fire "${FX}" "a macro_rules! body holding the call is red" \
    "FAIL: ENV_MUTATION: src/a.rs:3:"

fresh crates-root
put crates/x/src/lib.rs 'pub fn boot() {
    unsafe { std::env::remove_var("X") };
}'
assert_fire "${FX}" "a call under crates/x/src/ is red" \
    "FAIL: ENV_MUTATION: crates/x/src/lib.rs:2:"

fresh after-string-slashes
put src/a.rs 'pub fn boot() {
    let url = "http://example.test/path"; unsafe { std::env::set_var("X", "1") };
}'
assert_fire "${FX}" "a // inside a string literal does not hide a later call on the line" \
    "FAIL: ENV_MUTATION: src/a.rs:2:"

fresh after-block-comment
put src/a.rs '/* a block comment
   spanning lines */
pub fn boot() {
    unsafe { std::env::set_var("X", "1") };
}'
assert_fire "${FX}" "line numbers stay correct after a multi-line block comment" \
    "FAIL: ENV_MUTATION: src/a.rs:4:"

fresh benches-root
mkdir -p "${FX}/benches"
put benches/b.rs 'fn bench() {
    unsafe { std::env::set_var("X", "1") };
}'
assert_fire "${FX}" "a call under benches/ is red when benches/ exists" \
    "FAIL: ENV_MUTATION: benches/b.rs:2:"

fresh examples-excluded
put examples/demo.rs 'fn main() {
    unsafe { std::env::set_var("X", "1") };
}'
assert_silent "${FX}" "examples/ is excluded on purpose and stays silent" "STATUS: OK"

# --- Boundary: zero, exactly one --------------------------------------------

fresh boundary-zero
assert_exit "${FX}" "exactly zero occurrences is STATUS: OK exit 0" 0 "STATUS: OK"

fresh boundary-one
put src/a.rs 'pub fn boot() {
    unsafe { std::env::set_var("X", "1") };
}'
assert_exit "${FX}" "exactly one occurrence is STATUS: FAIL exit 1" 1 "STATUS: FAIL"
assert_line_count "${FX}" "exactly one occurrence prints exactly one ENV_MUTATION line" \
    "FAIL: ENV_MUTATION:" 1

# --- The value is never printed ---------------------------------------------

fresh no-value-leak
put src/a.rs 'pub fn boot() {
    unsafe { std::env::set_var("PLANTED_LABEL", "inert-planted-value-9f2c") };
}'
assert_fire "${FX}" "the call carrying the planted value is red" \
    "FAIL: ENV_MUTATION: src/a.rs:2:"
assert_output_lacks "${FX}" "the value being set is never printed" "inert-planted-value-9f2c"

# --- ENV_MUTATION: passing cases --------------------------------------------

fresh comment-only
put src/a.rs '// set_var is banned here
/* so is remove_var */
pub fn boot() {}'
assert_silent "${FX}" "a // or /* */ comment that mentions set_var is silent" "STATUS: OK"

fresh doc-comment
put src/a.rs '/// Never call set_var from library code.
//! Crate docs: remove_var is banned too.
pub fn boot() {}'
assert_silent "${FX}" "a /// or //! doc line that mentions set_var is silent" "STATUS: OK"

fresh lookalike
put src/a.rs 'pub fn offset_variance(offset: u32, variance: u32) -> u32 {
    let test_set_var_count = offset + variance;
    let unset_vars = 0;
    test_set_var_count + unset_vars
}'
assert_silent "${FX}" "an identifier that merely contains the word is silent" "STATUS: OK"

# --- PROBE_TARGET_MISSING ---------------------------------------------------

fresh no-tests-root
rm -rf "${FX}/tests"
assert_exit "${FX}" "a missing tests/ root is PROBE_TARGET_MISSING exit 2" 2 \
    "STATUS: PROBE_TARGET_MISSING" "PROBE_TARGET_MISSING: tests"

fresh no-src-root
rm -rf "${FX}/src"
assert_exit "${FX}" "a missing src/ root is PROBE_TARGET_MISSING exit 2" 2 \
    "STATUS: PROBE_TARGET_MISSING" "PROBE_TARGET_MISSING: src"

fresh no-crates-root
rm -rf "${FX}/crates"
assert_exit "${FX}" "a missing crates/ root is PROBE_TARGET_MISSING exit 2" 2 \
    "STATUS: PROBE_TARGET_MISSING" "PROBE_TARGET_MISSING: crates"

EMPTY="${SCRATCH}/empty-tree"
mkdir -p "${EMPTY}/src" "${EMPTY}/tests" "${EMPTY}/crates"
assert_exit "${EMPTY}" "a tree with the roots but zero .rs files is PROBE_TARGET_MISSING" 2 \
    "STATUS: PROBE_TARGET_MISSING" "PROBE_TARGET_MISSING: no .rs file"

# --- Allowlist: failing cases first -----------------------------------------
#
# Format: <path>|<snippet>|<reason>. An entry exempts only findings in that exact
# path whose line contains the snippet. Each fixture plants its own allowlist at
# <root>/scripts/check-env-mutation.allowlist.

# plant_allow TEXT -> writes TEXT as the fixture's allowlist.
plant_allow() {
    put scripts/check-env-mutation.allowlist "$1"
}

fresh allow-stale
put src/a.rs 'pub fn boot() {}'
plant_allow 'src/a.rs|RUST_BACKTRACE|std panic hook reads it directly'
assert_fire "${FX}" "an entry whose call was deleted fails STALE_ALLOW" \
    "STATUS: FAIL" "FAIL: STALE_ALLOW: scripts/check-env-mutation.allowlist:1:"

fresh allow-wrong-path
put src/a.rs 'pub fn boot() {
    unsafe { std::env::set_var("RUST_BACKTRACE", "1") };
}'
put src/b.rs 'pub fn other() {}'
plant_allow 'src/b.rs|RUST_BACKTRACE|std panic hook reads it directly'
assert_fire "${FX}" "an entry naming the right snippet but another path does not exempt" \
    "FAIL: ENV_MUTATION: src/a.rs:2:" "FAIL: STALE_ALLOW: scripts/check-env-mutation.allowlist:1:"

fresh allow-malformed
plant_allow 'src/a.rs|RUST_BACKTRACE'
assert_fire "${FX}" "a line with two fields is ALLOW_MALFORMED" \
    "STATUS: FAIL" "FAIL: ALLOW_MALFORMED: scripts/check-env-mutation.allowlist:1:"

fresh allow-no-reason
put src/a.rs 'pub fn boot() {
    unsafe { std::env::set_var("RUST_BACKTRACE", "1") };
}'
plant_allow 'src/a.rs|RUST_BACKTRACE|   '
assert_fire "${FX}" "an empty third field is ALLOW_NO_REASON" \
    "STATUS: FAIL" "FAIL: ALLOW_NO_REASON: scripts/check-env-mutation.allowlist:1:"

fresh allow-per-line
put src/a.rs 'pub fn boot() {
    unsafe { std::env::set_var("RUST_BACKTRACE", "1") };
    unsafe { std::env::set_var("OTHER_NAME", "2") };
}'
plant_allow 'src/a.rs|RUST_BACKTRACE|std panic hook reads it directly'
assert_fire "${FX}" "a second call on another line of the allowlisted file still fires" \
    "FAIL: ENV_MUTATION: src/a.rs:3:"
assert_line_count "${FX}" "only the un-exempted line is reported" "FAIL: ENV_MUTATION:" 1

# --- Allowlist: passing cases -----------------------------------------------

fresh allow-exempts-one
put src/a.rs 'pub fn boot() {
    unsafe { std::env::set_var("RUST_BACKTRACE", "1") };
}'
plant_allow 'src/a.rs|RUST_BACKTRACE|std panic hook reads it directly'
assert_silent "${FX}" "an entry matching exactly one finding exempts it and the run is OK" \
    "STATUS: OK"

fresh allow-comments-ignored
put src/a.rs 'pub fn boot() {
    unsafe { std::env::set_var("RUST_BACKTRACE", "1") };
}'
plant_allow '# format header: <path>|<snippet>|<reason>

   # an indented comment and a blank line above are ignored
src/a.rs|RUST_BACKTRACE|std panic hook reads it directly'
assert_silent "${FX}" "# lines and blank lines in the allowlist are ignored" "STATUS: OK"

fresh allow-header-only
plant_allow '# only the format header, no entries'
assert_silent "${FX}" "a header-only allowlist (the shipped shape) changes nothing" "STATUS: OK"

fresh allow-reason-with-pipes
put src/a.rs 'pub fn boot() {
    unsafe { std::env::set_var("RUST_BACKTRACE", "1") };
}'
plant_allow 'src/a.rs|RUST_BACKTRACE|read by std | and by the panic hook'
assert_silent "${FX}" "a reason that itself holds a pipe is still one reason" "STATUS: OK"

# --- The real tree is clean (Phase 69, plan 69-16) ---------------------------
#
# Plan 69-16 converted the last process-env mutation and populated the reasoned
# allowlist, so the real tree is asserted green here: a new set_var/remove_var
# in src/, tests/ or crates/ fails this harness as well as the gate itself.

assert_silent "${WORKSPACE_ROOT}" "the real tree has no process-env mutation outside the allowlist" \
    "STATUS: OK"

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

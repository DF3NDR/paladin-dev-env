#!/usr/bin/env bash
# check-key-shapes_test.sh
#
# Committed regression harness for scripts/check-key-shapes.sh (Phase 59,
# GATE-08). Same house pattern as tests/scripts/check-doc-models_test.sh and
# check-version-strings_test.sh: every fixture is built under one `mktemp -d`
# scratch directory removed on exit, and the guard is pointed at a fixture
# through the test-only KEY_SHAPES_ROOT and KEY_SHAPES_ALLOWLIST seams.
#
# A fixture is a throwaway `git init` directory whose files are `git add`ed
# (no commit and no identity are needed for `git ls-files`), because the guard
# scans exactly the tracked tree.
#
# Planted credential-shaped values are assembled at runtime from two halves,
# so this file never contains a complete match: it is itself a tracked file
# the scan reads, and the scanner reporting this file clean on the real tree is
# part of the contract. Every guard run is also checked against the whole list
# of assembled values: none may ever appear in the guard's output (T-59-24).
#
# Failing cases are asserted FIRST ("prove it fails"), then passing cases, then
# the real tree, and last a checksum assertion that this run mutated nothing.
#
# Usage:  ./tests/scripts/check-key-shapes_test.sh
#         Or via `make test-shell-guards`.
# Exit:   0 if every assertion passes; non-zero otherwise.

set -uo pipefail

WORKSPACE_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
GUARD="${WORKSPACE_ROOT}/scripts/check-key-shapes.sh"

if [ ! -f "${GUARD}" ]; then
    echo "ERROR: guard script not found at ${GUARD}" >&2
    exit 1
fi

SCRATCH="$(mktemp -d "${TMPDIR:-/tmp}/check-key-shapes-test.XXXXXX")"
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

# Every value this harness assembles; none may appear in any guard output.
SECRETS=()

# mk_secret NAME HALF_A HALF_B -> sets the variable NAME to HALF_A+HALF_B and
# records it so every guard run is checked for leaking it.
mk_secret() {
    printf -v "$1" '%s%s' "$2" "$3"
    SECRETS+=("${!1}")
}

mk_secret KEY_AWS "AKIA" "ABCDEFGHIJKLMNOP"
mk_secret KEY_AWS2 "AKIA" "QRSTUVWXYZ234567"

# fresh NAME -> a new git repository SCRATCH/NAME, $FX set to it, and an empty
# allowlist SCRATCH/NAME.allow in $AL.
fresh() {
    FX="${SCRATCH}/$1"
    AL="${SCRATCH}/$1.allow"
    mkdir -p "${FX}"
    git -C "${FX}" init -q
    : >"${AL}"
}

# put FILE TEXT -> writes TEXT as the content of FILE (relative to $FX), stages
# it, and sets $PLANT_LINE to the number of its last line.
put() {
    mkdir -p "$(dirname "${FX}/$1")"
    printf '%s\n' "$2" >"${FX}/$1"
    git -C "${FX}" add -- "$1"
    PLANT_LINE="$(wc -l <"${FX}/$1" | tr -d ' ')"
}

# append FILE TEXT -> appends a line to FILE, re-stages it.
append() {
    printf '%s\n' "$2" >>"${FX}/$1"
    git -C "${FX}" add -- "$1"
    PLANT_LINE="$(wc -l <"${FX}/$1" | tr -d ' ')"
}

# allow LINE -> appends one allowlist line to $AL.
allow() {
    printf '%s\n' "$1" >>"${AL}"
}

# run_guard ROOT ALLOWLIST -> sets $LAST_OUTPUT and $LAST_STATUS; also fails the
# run if any assembled secret appears in the output.
run_guard() {
    LAST_OUTPUT="$(KEY_SHAPES_ROOT="$1" KEY_SHAPES_ALLOWLIST="$2" "${GUARD}" 2>&1)"
    LAST_STATUS=$?
    local secret
    for secret in "${SECRETS[@]}"; do
        if grep -qF -- "${secret}" <<<"${LAST_OUTPUT}"; then
            echo "FAIL: guard output leaked a complete planted value (${secret:0:6}...)"
            FAILED=$((FAILED + 1))
        fi
    done
}

# assert_fire ROOT ALLOWLIST DESC NEEDLE... -> non-zero exit AND every NEEDLE
# appears in the output.
assert_fire() {
    local root="$1" al="$2" desc="$3"
    shift 3
    ASSERTIONS=$((ASSERTIONS + 1))
    run_guard "${root}" "${al}"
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

# assert_silent ROOT ALLOWLIST DESC [NEEDLE...] -> zero exit AND every NEEDLE
# appears.
assert_silent() {
    local root="$1" al="$2" desc="$3"
    shift 3
    ASSERTIONS=$((ASSERTIONS + 1))
    run_guard "${root}" "${al}"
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

# assert_lacks DESC NEEDLE -> the last guard output does not contain NEEDLE.
assert_lacks() {
    ASSERTIONS=$((ASSERTIONS + 1))
    if grep -qF -- "$2" <<<"${LAST_OUTPUT}"; then
        echo "FAIL: output for '$1' unexpectedly contains: $2"
        echo "${LAST_OUTPUT}" | sed 's/^/  | /'
        FAILED=$((FAILED + 1))
        return
    fi
    echo "PASS (absent): $1"
}

# --- Failing cases first ----------------------------------------------------

fresh aws-planted
put src/config.txt "access = ${KEY_AWS}"
assert_fire "${FX}" "${AL}" "a planted AWS access key id is red and named" \
    "KEY_SHAPE" "src/config.txt:${PLANT_LINE}: aws-access-key-id (AKIAAB" "FAIL:"
assert_lacks "AWS output is cut to a 6-character prefix" "AKIAABC"

fresh aws-other-path
put src/a.txt "k = ${KEY_AWS}"
put src/b.txt "k = ${KEY_AWS}"
allow "src/a.txt|${KEY_AWS}|test fixture"
assert_fire "${FX}" "${AL}" "an exemption covers one path only: the same literal elsewhere fails" \
    "src/b.txt:" "KEY_SHAPE"
assert_lacks "the exempt path is not reported" "src/a.txt:"

fresh aws-second-literal
put src/a.txt "k = ${KEY_AWS}"
append src/a.txt "k2 = ${KEY_AWS2}"
allow "src/a.txt|${KEY_AWS}|test fixture"
assert_fire "${FX}" "${AL}" "a second real-shaped literal in an already-exempt file still fails" \
    "src/a.txt:${PLANT_LINE}: aws-access-key-id (AKIAQR"
assert_lacks "the exempt first literal is not reported" "src/a.txt:1:"

fresh aws-stale
put src/a.txt "nothing secret here"
allow "src/a.txt|${KEY_AWS}|a literal that is gone"
assert_fire "${FX}" "${AL}" "an allowlist entry that matches nothing is STALE_ALLOW" \
    "STALE_ALLOW" "(AKIAAB"

fresh aws-tracked-allowlist-comment
put src/a.txt "clean"
put scripts/check-key-shapes.allowlist "# a real value in a comment: ${KEY_AWS}"
assert_fire "${FX}" "${FX}/scripts/check-key-shapes.allowlist" \
    "a literal in the allowlist file's own comment is not exempt" \
    "scripts/check-key-shapes.allowlist:1: aws-access-key-id"

# Zero tracked files is a named failure, never a pass.
fresh empty-repo
assert_fire "${FX}" "${AL}" "a repository with zero tracked files is NO_TRACKED_FILES" \
    "NO_TRACKED_FILES"

mkdir -p "${SCRATCH}/not-a-repo"
printf 'x\n' >"${SCRATCH}/not-a-repo/f.txt"
: >"${SCRATCH}/not-a-repo.allow"
assert_fire "${SCRATCH}/not-a-repo" "${SCRATCH}/not-a-repo.allow" \
    "a directory that is not a git repository is GIT_MISSING" "GIT_MISSING"

# --- Passing cases ----------------------------------------------------------

fresh aws-exempt
put src/a.txt "k = ${KEY_AWS}"
allow "# a header comment"
allow ""
allow "src/a.txt|${KEY_AWS}|test fixture, not a live credential"
assert_silent "${FX}" "${AL}" "an exact per-literal, per-path allowlist entry passes" \
    "STATUS: OK" "allowlisted: 1"

fresh aws-tracked-allowlist
put src/a.txt "k = ${KEY_AWS}"
put scripts/check-key-shapes.allowlist "src/a.txt|${KEY_AWS}|test fixture, not a live credential"
assert_silent "${FX}" "${FX}/scripts/check-key-shapes.allowlist" \
    "an allowlist file that is itself tracked is not flagged for its own literal field" \
    "STATUS: OK"

fresh clean-tree
put README.md "nothing to see"
put src/a.txt "AKIA is only a prefix, AKIAshort is too short"
assert_silent "${FX}" "${AL}" "a tree with no key shape passes" "STATUS: OK" "0 credential key shape"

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

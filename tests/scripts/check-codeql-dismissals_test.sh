#!/usr/bin/env bash
# check-codeql-dismissals_test.sh
#
# Committed regression harness for scripts/check-codeql-dismissals.sh
# (18-04). Mirrors tests/scripts/check-workflow-triggers_test.sh's
# fixture-lifecycle pattern: every fixture is built under a single
# `mktemp -d` scratch directory removed on exit via a trap, the real tree
# is only ever read, and a closing assertion double-checks nothing real
# was mutated.
#
# This proves the guard fails FIRST, not merely that it passes: every
# malformed-register case is asserted to produce a non-zero exit and a named
# rejection message, before either passing case (a well-formed populated
# register, and a well-formed empty one) is treated as evidence the guard
# works at all. The anchor cases read a fixture source file under
# ${SCRATCH}/repo, so they never depend on a line number in the real tree.
#
# Fixtures accumulate into $FAILED rather than exiting on the first
# mismatch, matching the "report everything, don't short-circuit" house
# style the guard itself follows.
#
# Usage:  ./tests/scripts/check-codeql-dismissals_test.sh
#         Or via `make test-shell-guards`.
# Exit:   0 if every assertion passes; non-zero otherwise, with a report of
#         which assertion(s) failed.

set -uo pipefail

WORKSPACE_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
GUARD="${WORKSPACE_ROOT}/scripts/check-codeql-dismissals.sh"
REAL_REGISTER="${WORKSPACE_ROOT}/CODEQL-DISMISSALS.md"

if [ ! -f "${GUARD}" ]; then
    echo "ERROR: guard script not found at ${GUARD}" >&2
    exit 1
fi

SCRATCH="$(mktemp -d "${TMPDIR:-/tmp}/check-codeql-dismissals-test.XXXXXX")"
cleanup() {
    rm -rf "${SCRATCH}"
}
trap cleanup EXIT

FAILED=0
ASSERTIONS=0

# Checksum of the real register, to prove the run never mutates it. A checksum
# rather than a version-control status, so the harness also runs on a tree with
# an uncommitted register edit.
BEFORE_SUM="$(cksum "${REAL_REGISTER}")"

# A future review_date safe against this test's own runtime -- pinned far
# enough out that it never accidentally passes the staleness clause.
FUTURE_DATE="2099-12-31"
PAST_DATE="2000-01-01"

# The fixture repository root: one source file of six known lines that the
# fixture rows point into.
FIXTURE_ROOT="${SCRATCH}/repo"
mkdir -p "${FIXTURE_ROOT}/src"
cat > "${FIXTURE_ROOT}/src/sample.rs" <<'RS'
fn sample() {
    let first_value = 1;
    let sample_value = 3;
    let other_value = 4;
    let relocated_value = 5;
}
RS

# A `path` and the matching anchor for fixtures that are not testing the
# reachability or anchor clauses, so neither fires incidentally.
REACHABLE_PATH="src/sample.rs:3"
ANCHOR="let sample_value = 3;"

# write_register FILE DECLARED ENTRIES_TOML -> writes a minimal, well-formed
# CODEQL-DISMISSALS.md-shaped fixture with the given declared count and raw
# TOML entries block.
write_register() {
    local file="$1" declared="$2" entries="$3"
    {
        echo "# CodeQL Alert Dismissal Register (fixture)"
        echo ""
        echo "Declared dismissals: ${declared}"
        echo ""
        echo "<!-- BEGIN MACHINE-READABLE REGISTER -->"
        echo '```toml'
        echo "${entries}"
        echo '```'
        echo "<!-- END MACHINE-READABLE REGISTER -->"
    } > "${file}"
}

# one_entry ALERT_NUM PATH REVIEW_DATE ANCHOR -> a single [[dismissal]] TOML
# block with every field populated. An empty ANCHOR leaves the `anchor = ` line
# out altogether.
one_entry() {
    local alert_num="$1" path="$2" review_date="$3" anchor="${4:-}"
    cat <<TOML
[[dismissal]]
alert_number = ${alert_num}
rule_id = "rust/hard-coded-cryptographic-value"
path = "${path}"
why_present = "fixture why_present"
why_dismissed = "fixture why_dismissed"
dismissed_reason = "used in tests"
owner = "DF3NDR"
review_date = "${review_date}"
scope = "fixture scope"
compensating_control = "fixture compensating_control"
revisit_condition = "fixture revisit_condition"
TOML
    if [ -n "${anchor}" ]; then
        printf "anchor = '%s'\n" "${anchor}"
    fi
}

# run_guard REGISTER [REPO_ROOT] -> sets $LAST_OUTPUT and $LAST_STATUS
run_guard() {
    local register="$1" repo_root="${2:-${WORKSPACE_ROOT}}"
    LAST_OUTPUT="$("${GUARD}" "${register}" "${repo_root}" 2>&1)"
    LAST_STATUS=$?
}

# assert_fire REGISTER REPO_ROOT NEEDLE DESC [NEEDLE...] -> expects non-zero
# exit AND $LAST_OUTPUT to contain every NEEDLE (pins which clause fired and
# what it reported, not just that something did).
assert_fire() {
    local register="$1" repo_root="$2" needle="$3" desc="$4"
    shift 4
    local extra
    ASSERTIONS=$((ASSERTIONS + 1))
    run_guard "${register}" "${repo_root}"
    if [ "${LAST_STATUS}" -eq 0 ]; then
        echo "FAIL: expected non-zero exit for: ${desc} (got 0)"
        FAILED=$((FAILED + 1))
        return
    fi
    if ! grep -qF -- "${needle}" <<<"${LAST_OUTPUT}"; then
        echo "FAIL: expected output to contain '${needle}' for: ${desc}"
        echo "${LAST_OUTPUT}" | sed 's/^/  | /'
        FAILED=$((FAILED + 1))
        return
    fi
    for extra in "$@"; do
        if ! grep -qF -- "${extra}" <<<"${LAST_OUTPUT}"; then
            echo "FAIL: expected output to contain '${extra}' for: ${desc}"
            echo "${LAST_OUTPUT}" | sed 's/^/  | /'
            FAILED=$((FAILED + 1))
            return
        fi
    done
    echo "PASS (fire): ${desc}"
}

# assert_silent REGISTER REPO_ROOT DESC -> expects zero exit.
assert_silent() {
    local register="$1" repo_root="$2" desc="$3"
    ASSERTIONS=$((ASSERTIONS + 1))
    run_guard "${register}" "${repo_root}"
    if [ "${LAST_STATUS}" -ne 0 ]; then
        echo "FAIL: expected zero exit (silent) for: ${desc} (got ${LAST_STATUS})"
        echo "${LAST_OUTPUT}" | sed 's/^/  | /'
        FAILED=$((FAILED + 1))
        return
    fi
    echo "PASS (silent): ${desc}"
}

CLAUSE_SCHEMA='CLAUSE_SCHEMA'
CLAUSE_DRIFT='CLAUSE_DRIFT'
CLAUSE_STALENESS='CLAUSE_STALENESS'
CLAUSE_UNIQUENESS='CLAUSE_UNIQUENESS'
CLAUSE_REACHABILITY='CLAUSE_REACHABILITY'
CLAUSE_ANCHOR='CLAUSE_ANCHOR'
MISSING_REGISTER='MISSING_REGISTER'

# --- 1. Missing field: drop `owner` from an otherwise well-formed entry. ---
f="${SCRATCH}/missing-field.md"
entry="$(one_entry 1 "${REACHABLE_PATH}" "${FUTURE_DATE}" "${ANCHOR}")"
entry="$(grep -v '^owner = ' <<<"${entry}")"
write_register "${f}" 1 "${entry}"
assert_fire "${f}" "${FIXTURE_ROOT}" "${CLAUSE_SCHEMA}" "an entry missing the owner field"

# --- 1a. Missing anchor: no `anchor = ` line at all. --------------------------
f="${SCRATCH}/missing-anchor.md"
write_register "${f}" 1 "$(one_entry 11 "${REACHABLE_PATH}" "${FUTURE_DATE}" "")"
assert_fire "${f}" "${FIXTURE_ROOT}" "${CLAUSE_SCHEMA}" "an entry with no anchor field" \
    "alert_number=11" "anchor"

# --- 2. Past review_date. ---
f="${SCRATCH}/past-review-date.md"
write_register "${f}" 1 "$(one_entry 2 "${REACHABLE_PATH}" "${PAST_DATE}" "${ANCHOR}")"
assert_fire "${f}" "${FIXTURE_ROOT}" "${CLAUSE_STALENESS}" "a review_date already in the past"

# --- 3. Declared-count mismatch: header says 2, payload holds 1. ---
f="${SCRATCH}/count-mismatch.md"
write_register "${f}" 2 "$(one_entry 3 "${REACHABLE_PATH}" "${FUTURE_DATE}" "${ANCHOR}")"
assert_fire "${f}" "${FIXTURE_ROOT}" "${CLAUSE_DRIFT}" "a declared count that disagrees with the entry count"

# --- 4. Duplicate alert_number across two otherwise well-formed entries. ---
f="${SCRATCH}/duplicate-alert.md"
e1="$(one_entry 4 "${REACHABLE_PATH}" "${FUTURE_DATE}" "${ANCHOR}")"
e2="$(one_entry 4 "${REACHABLE_PATH}" "${FUTURE_DATE}" "${ANCHOR}")"
write_register "${f}" 2 "$(printf '%s\n\n%s\n' "${e1}" "${e2}")"
assert_fire "${f}" "${FIXTURE_ROOT}" "${CLAUSE_UNIQUENESS}" "a duplicate alert_number across two entries"

# --- 5. Missing register file entirely. ---
assert_fire "${SCRATCH}/does-not-exist.md" "${FIXTURE_ROOT}" "${MISSING_REGISTER}" "a register file that does not exist"

# --- 5a. Bonus: reachability clause fires on a path that does not exist and
#         whose scope does not record removal. --------------------------------
f="${SCRATCH}/unreachable-path.md"
write_register "${f}" 1 "$(one_entry 5 "src/does/not/exist.rs" "${FUTURE_DATE}" "${ANCHOR}")"
assert_fire "${f}" "${FIXTURE_ROOT}" "${CLAUSE_REACHABILITY}" "a path that does not exist and whose scope does not record removal"

# --- 5b. Anchor: line N no longer holds the anchor; it moved to line 5. ------
f="${SCRATCH}/anchor-moved.md"
write_register "${f}" 1 "$(one_entry 71 "${REACHABLE_PATH}" "${FUTURE_DATE}" "let relocated_value = 5;")"
assert_fire "${f}" "${FIXTURE_ROOT}" "${CLAUSE_ANCHOR}" "an anchor that moved to another line" \
    "alert_number=71" "line 3 of src/sample.rs" "lines that hold it now: 5."

# --- 5c. Anchor: no line of the file holds it. --------------------------------
f="${SCRATCH}/anchor-gone.md"
write_register "${f}" 1 "$(one_entry 72 "${REACHABLE_PATH}" "${FUTURE_DATE}" "let deleted_value = 9;")"
assert_fire "${f}" "${FIXTURE_ROOT}" "${CLAUSE_ANCHOR}" "an anchor that no line of the file holds" \
    "alert_number=72" "line 3 of src/sample.rs" "lines that hold it now: no line."

# --- 5d. Anchor: the row's line number is past the end of the file. -----------
f="${SCRATCH}/anchor-beyond-end.md"
write_register "${f}" 1 "$(one_entry 73 "src/sample.rs:40" "${FUTURE_DATE}" "${ANCHOR}")"
assert_fire "${f}" "${FIXTURE_ROOT}" "${CLAUSE_ANCHOR}" "a line number past the end of the file" \
    "alert_number=73" "line 40 of src/sample.rs" "lines that hold it now: 3."

# --- 5e. Anchor: line 0 is not a line, and must not wrap to the last one. -----
f="${SCRATCH}/anchor-line-zero.md"
write_register "${f}" 1 "$(one_entry 74 "src/sample.rs:0" "${FUTURE_DATE}" "${ANCHOR}")"
assert_fire "${f}" "${FIXTURE_ROOT}" "${CLAUSE_ANCHOR}" "a line number of zero" \
    "alert_number=74" "line 0 of src/sample.rs"

# --- 5f. Anchor: given, but the path names no line. ---------------------------
f="${SCRATCH}/anchor-no-line-number.md"
write_register "${f}" 1 "$(one_entry 75 "src/sample.rs" "${FUTURE_DATE}" "${ANCHOR}")"
assert_fire "${f}" "${FIXTURE_ROOT}" "${CLAUSE_ANCHOR}" "a path with no line number while an anchor is given" \
    "alert_number=75" "has no line number"

# --- 5g. Anchor: too short to identify a statement, although line 3 holds it. -
f="${SCRATCH}/anchor-too-short.md"
write_register "${f}" 1 "$(one_entry 76 "${REACHABLE_PATH}" "${FUTURE_DATE}" "  = 3;    ")"
assert_fire "${f}" "${FIXTURE_ROOT}" "${CLAUSE_ANCHOR}" "an anchor shorter than 8 characters after trimming" \
    "alert_number=76" "too short to identify a statement"

# --- 5h. A removed file: clause 5 owns it, the anchor clause is skipped. ------
f="${SCRATCH}/anchor-removed-file.md"
entry="$(one_entry 77 "src/gone.rs:3" "${FUTURE_DATE}" "${ANCHOR}")"
entry="$(sed 's/^scope = .*/scope = "the file was removed with its feature"/' <<<"${entry}")"
write_register "${f}" 1 "${entry}"
assert_silent "${f}" "${FIXTURE_ROOT}" "a removed file recorded in scope, anchor clause skipped"

# --- 6. Passing case: a well-formed populated register. -----------------------
f="${SCRATCH}/well-formed.md"
write_register "${f}" 1 "$(one_entry 6 "${REACHABLE_PATH}" "${FUTURE_DATE}" "${ANCHOR}")"
assert_silent "${f}" "${FIXTURE_ROOT}" "a well-formed populated register"

# --- 7. Passing case: a well-formed EMPTY register (declared 0, zero rows). ---
f="${SCRATCH}/well-formed-empty.md"
write_register "${f}" 0 ""
assert_silent "${f}" "${FIXTURE_ROOT}" "a well-formed empty register with declared count 0"

# --- 8. The real, unmodified register passes clean. ---------------------------
assert_silent "${REAL_REGISTER}" "${WORKSPACE_ROOT}" "real unmodified CODEQL-DISMISSALS.md"

# --- Idempotency: two runs against the same input are byte-identical. --------
ASSERTIONS=$((ASSERTIONS + 1))
out1="$("${GUARD}" "${REAL_REGISTER}" "${WORKSPACE_ROOT}" 2>&1)"
status1=$?
out2="$("${GUARD}" "${REAL_REGISTER}" "${WORKSPACE_ROOT}" 2>&1)"
status2=$?
if [ "${out1}" = "${out2}" ] && [ "${status1}" -eq "${status2}" ]; then
    echo "PASS (idempotent): two runs against the real register are byte-identical"
else
    echo "FAIL: two runs against the real register were not byte-identical"
    FAILED=$((FAILED + 1))
fi

# --- The real tree must never be mutated by this test. ------------------------
ASSERTIONS=$((ASSERTIONS + 1))
AFTER_SUM="$(cksum "${REAL_REGISTER}")"
if [ "${BEFORE_SUM}" = "${AFTER_SUM}" ]; then
    echo "PASS (no mutation): the real register is byte-identical before and after"
else
    echo "FAIL: CODEQL-DISMISSALS.md was mutated by this test run"
    FAILED=$((FAILED + 1))
fi

echo ""
if [ "${FAILED}" -eq 0 ]; then
    echo "✅ ${ASSERTIONS} assertion(s) passed."
    exit 0
else
    echo "❌ ${FAILED}/${ASSERTIONS} assertion(s) failed."
    exit 1
fi

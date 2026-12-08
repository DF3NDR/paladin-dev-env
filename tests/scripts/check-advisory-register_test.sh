#!/usr/bin/env bash
# check-advisory-register_test.sh
#
# Committed regression harness for scripts/check-advisory-register.sh
# (Phase 59, GATE-06, D-04). Mirrors the house pattern used by
# tests/scripts/check-version-strings_test.sh: every fixture tree is built
# under a single `mktemp -d` scratch directory removed on exit via a trap, and
# the guard is pointed at a fixture through the test-only
# ADVISORY_REGISTER_ROOT seam. The clock is pinned through the test-only
# ADVISORY_REGISTER_TODAY seam, so no case here depends on the day it runs.
#
# Every case starts from `make_tree`, a copy of the real SECURITY-EXCEPTIONS.md,
# deny.toml, .cargo/audit.toml and Cargo.lock, and changes exactly one thing.
# Failing cases are asserted FIRST ("prove it fails"), then the passing cases,
# then the real tree, and last a checksum assertion that this run never mutated
# the real input files.
#
# Usage:  ./tests/scripts/check-advisory-register_test.sh
#         Or via `make test-shell-guards`.
# Exit:   0 if every assertion passes; non-zero otherwise, with a report of
#         which assertion(s) failed.

set -uo pipefail

WORKSPACE_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
GUARD="${WORKSPACE_ROOT}/scripts/check-advisory-register.sh"

if [ ! -f "${GUARD}" ]; then
    echo "ERROR: guard script not found at ${GUARD}" >&2
    exit 1
fi

if ! command -v python3 >/dev/null 2>&1; then
    echo "ERROR: python3 is required by this harness." >&2
    exit 1
fi

SCRATCH="$(mktemp -d "${TMPDIR:-/tmp}/check-advisory-register-test.XXXXXX")"
cleanup() {
    rm -rf "${SCRATCH}"
}
trap cleanup EXIT

FAILED=0
ASSERTIONS=0

# The pinned clock for every case. A fixed in-window date: the real register's
# earliest review_date is later than this, so the real tree is green at it.
PINNED_TODAY="2026-12-02"

# Checksums of the real input files, to prove the run never mutates them.
real_sums() {
    (
        cd "${WORKSPACE_ROOT}" || exit 1
        cksum SECURITY-EXCEPTIONS.md deny.toml .cargo/audit.toml Cargo.lock
    )
}
BEFORE_SUMS="$(real_sums)"

# make_tree DIR -> a fixture root holding a copy of the four real inputs.
make_tree() {
    local d="$1"
    mkdir -p "${d}/.cargo"
    cp "${WORKSPACE_ROOT}/SECURITY-EXCEPTIONS.md" "${d}/SECURITY-EXCEPTIONS.md"
    cp "${WORKSPACE_ROOT}/deny.toml" "${d}/deny.toml"
    cp "${WORKSPACE_ROOT}/.cargo/audit.toml" "${d}/.cargo/audit.toml"
    cp "${WORKSPACE_ROOT}/Cargo.lock" "${d}/Cargo.lock"
}

# fresh NAME -> builds SCRATCH/NAME and sets $FX to it.
fresh() {
    FX="${SCRATCH}/$1"
    make_tree "${FX}"
}

# set_field ID FIELD TOML_VALUE -> in the fixture register, rewrites the line
# `FIELD = ...` inside the row whose id is ID to `FIELD = TOML_VALUE` (the value
# is raw TOML, quotes included). With TOML_VALUE of the literal word __DELETE__
# the line is removed instead. Fails loudly if the row or field is not found.
set_field() {
    python3 -I - "${FX}/SECURITY-EXCEPTIONS.md" "$1" "$2" "$3" <<'PY'
import re
import sys

path, row_id, field, value = sys.argv[1:5]
text = open(path, encoding="utf-8").read()
blocks = text.split("[[exception]]")
out = [blocks[0]]
done = False
for block in blocks[1:]:
    if f'id = "{row_id}"' in block and not done:
        pat = re.compile(rf"^{re.escape(field)} = .*$", re.MULTILINE)
        if not pat.search(block):
            sys.exit(f"field {field} not found in row {row_id}")
        if value == "__DELETE__":
            block = pat.sub("", block, count=1).replace("\n\n\n", "\n\n")
        else:
            block = pat.sub(lambda _m: f"{field} = {value}", block, count=1)
        done = True
    out.append(block)
if not done:
    sys.exit(f"row {row_id} not found")
open(path, "w", encoding="utf-8").write("[[exception]]".join(out))
PY
    local rc=$?
    if [ "${rc}" -ne 0 ]; then
        echo "HARNESS ERROR: set_field $1 $2 failed" >&2
        exit 2
    fi
}

# set_lock CRATE VERSION... -> rewrites the fixture Cargo.lock so CRATE is
# locked at exactly the listed versions, in the listed order. Existing
# [[package]] blocks for CRATE are removed and the new ones are appended at the
# end of the file, so the order in which the versions appear is the argument
# order and nothing else.
set_lock() {
    python3 -I - "${FX}/Cargo.lock" "$@" <<'PYLOCK'
import re
import sys

path, crate, *versions = sys.argv[1:]
text = open(path, encoding="utf-8").read()
head, *blocks = text.split("[[package]]\n")
kept = []
for block in blocks:
    m = re.match(r'name = "([^"]+)"', block)
    if m and m.group(1) == crate:
        continue
    kept.append(block)
new = [f'name = "{crate}"\nversion = "{v}"\n\n' for v in versions]
out = head + "".join("[[package]]\n" + b for b in kept + new)
open(path, "w", encoding="utf-8").write(out.rstrip("\n") + "\n")
PYLOCK
    if [ $? -ne 0 ]; then
        echo "HARNESS ERROR: set_lock $* failed" >&2
        exit 2
    fi
}

# tree_sums DIR -> checksums of every file under DIR, for the no-mutation case.
tree_sums() {
    (cd "$1" && find . -type f | LC_ALL=C sort | xargs cksum)
}

# run_guard ROOT TODAY -> sets $LAST_OUTPUT and $LAST_STATUS. Both seams are
# always set so no case depends on the real clock or the real tree.
run_guard() {
    LAST_OUTPUT="$(ADVISORY_REGISTER_ROOT="$1" ADVISORY_REGISTER_TODAY="$2" "${GUARD}" 2>&1)"
    LAST_STATUS=$?
}

# assert_fire ROOT TODAY DESC NEEDLE... -> non-zero exit AND every NEEDLE
# appears in the output.
assert_fire() {
    local root="$1" today="$2" desc="$3"
    shift 3
    ASSERTIONS=$((ASSERTIONS + 1))
    run_guard "${root}" "${today}"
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

# assert_silent ROOT TODAY DESC [NEEDLE...] -> zero exit AND every NEEDLE
# appears in the output.
assert_silent() {
    local root="$1" today="$2" desc="$3"
    shift 3
    ASSERTIONS=$((ASSERTIONS + 1))
    run_guard "${root}" "${today}"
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

# --- Failing cases first (CLAUSE5: review_date) -----------------------------

fresh date-past
set_field RUSTSEC-2026-0187 review_date '"2026-12-01"'
assert_fire "${FX}" "${PINNED_TODAY}" "review_date one day before today is red" \
    "CLAUSE5_REVIEW_DATE_PASSED" "RUSTSEC-2026-0187" "2026-12-01"

fresh date-free-text
set_field RUSTSEC-2026-0187 review_date '"2027-03-31 or later"'
assert_fire "${FX}" "${PINNED_TODAY}" "free-text review_date is red" \
    "CLAUSE5_REVIEW_DATE_INVALID" "RUSTSEC-2026-0187"

fresh date-not-a-date
set_field RUSTSEC-2026-0187 review_date '"2026-02-30"'
assert_fire "${FX}" "${PINNED_TODAY}" "2026-02-30 is not a real calendar date" \
    "CLAUSE5_REVIEW_DATE_INVALID" "RUSTSEC-2026-0187"

fresh date-empty
set_field RUSTSEC-2026-0187 review_date '""'
assert_fire "${FX}" "${PINNED_TODAY}" "empty review_date is a named failure" \
    "CLAUSE5_REVIEW_DATE_INVALID" "RUSTSEC-2026-0187"

fresh date-day-after
set_field RUSTSEC-2026-0187 review_date '"2026-12-31"'
assert_fire "${FX}" "2027-01-01" "TODAY one day after the review date is red (adjacency)" \
    "CLAUSE5_REVIEW_DATE_PASSED" "RUSTSEC-2026-0187" "2026-12-31"

fresh today-bad
assert_fire "${FX}" "not-a-date" "a non-ISO ADVISORY_REGISTER_TODAY is a named failure" \
    "ADVISORY_REGISTER_TODAY"

# --- Failing cases (CLAUSE4: locked version inside patched / unaffected) ----

fresh patched-lopdf
set_lock lopdf 0.42.0
assert_fire "${FX}" "${PINNED_TODAY}" \
    "lopdf locked at 0.42.0, exactly the patched floor, is inside the 0187 patched range" \
    "CLAUSE4_PATCHED" "RUSTSEC-2026-0187" "lopdf" "0.42.0"

fresh patched-both-quick-xml
set_lock quick-xml 0.41.0 0.41.1
assert_fire "${FX}" "${PINNED_TODAY}" "every locked quick-xml is patched: red" \
    "CLAUSE4_PATCHED" "RUSTSEC-2026-0194"

fresh patched-both-quick-xml-reversed
set_lock quick-xml 0.41.1 0.41.0
assert_fire "${FX}" "${PINNED_TODAY}" "every locked quick-xml is patched, reversed lock order: red" \
    "CLAUSE4_PATCHED" "RUSTSEC-2026-0194"

fresh patched-unaffected
set_field RUSTSEC-2026-0187 unaffected '["< 0.30.0"]'
set_lock lopdf 0.29.0
assert_fire "${FX}" "${PINNED_TODAY}" "lopdf locked inside unaffected (< 0.30.0) is red" \
    "CLAUSE4_PATCHED" "RUSTSEC-2026-0187" "0.29.0"

fresh bad-requirement
set_field RUSTSEC-2026-0187 patched '["=> 1.0"]'
assert_fire "${FX}" "${PINNED_TODAY}" "an unparseable patched requirement is a named failure" \
    "CLAUSE4_BAD_REQUIREMENT" "RUSTSEC-2026-0187" "=> 1.0"

fresh bad-requirement-unaffected
set_field RUSTSEC-2026-0187 unaffected '["~~ 1"]'
assert_fire "${FX}" "${PINNED_TODAY}" "an unparseable unaffected requirement is a named failure" \
    "CLAUSE4_BAD_REQUIREMENT" "RUSTSEC-2026-0187"

fresh bad-lock-version
set_lock lopdf 3.x.0
assert_fire "${FX}" "${PINNED_TODAY}" "an unparseable locked version is a named failure, never a skip" \
    "CLAUSE4_BAD_REQUIREMENT" "RUSTSEC-2026-0187"

fresh missing-patched
set_field RUSTSEC-2026-0187 patched __DELETE__
assert_fire "${FX}" "${PINNED_TODAY}" "a row missing the patched key fails the completeness check" \
    "CLAUSE2_INCOMPLETE_ROW" "RUSTSEC-2026-0187" "patched"

fresh missing-unaffected
set_field RUSTSEC-2026-0187 unaffected __DELETE__
assert_fire "${FX}" "${PINNED_TODAY}" "a row missing the unaffected key fails the completeness check" \
    "CLAUSE2_INCOMPLETE_ROW" "RUSTSEC-2026-0187" "unaffected"

fresh empty-date-and-missing-patched
set_field RUSTSEC-2026-0187 review_date '""'
set_field RUSTSEC-2026-0194 patched __DELETE__
assert_fire "${FX}" "${PINNED_TODAY}" "an empty review_date and a missing patched key are each named" \
    "CLAUSE5_REVIEW_DATE_INVALID" "RUSTSEC-2026-0187" "CLAUSE2_INCOMPLETE_ROW" "RUSTSEC-2026-0194"

fresh prerelease-release
set_field RUSTSEC-2026-0187 patched '[">= 0.10.0"]'
set_lock lopdf 0.10.0
assert_fire "${FX}" "${PINNED_TODAY}" "lopdf 0.10.0 release is inside an injected >= 0.10.0: red" \
    "CLAUSE4_PATCHED" "RUSTSEC-2026-0187"

# --- Passing cases (CLAUSE5) ------------------------------------------------

fresh date-equal-today
set_field RUSTSEC-2026-0187 review_date '"2026-12-02"'
assert_silent "${FX}" "${PINNED_TODAY}" "review_date equal to today is green (adjacency)"

fresh date-warn
set_field RUSTSEC-2026-0187 review_date '"2026-12-12"'
assert_silent "${FX}" "${PINNED_TODAY}" "review_date 10 days out is green and warns" \
    "::warning" "Advisory review due" "RUSTSEC-2026-0187"

fresh date-far
assert_silent "${FX}" "${PINNED_TODAY}" "every real review_date is far enough out: no warning"
if grep -qF '::warning' <<<"${LAST_OUTPUT}"; then
    echo "FAIL: the unmodified fixture register warns at ${PINNED_TODAY}"
    FAILED=$((FAILED + 1))
fi

# --- Passing cases (CLAUSE4) ------------------------------------------------

fresh two-versions-forward
set_lock quick-xml 0.32.0 0.41.0
assert_silent "${FX}" "${PINNED_TODAY}" \
    "quick-xml at 0.32.0 and 0.41.0: one vulnerable, one patched, green"

fresh two-versions-reversed
set_lock quick-xml 0.41.0 0.32.0
assert_silent "${FX}" "${PINNED_TODAY}" \
    "quick-xml at 0.41.0 and 0.32.0 (reversed lock order): same verdict, green"

fresh prerelease
set_field RUSTSEC-2026-0187 patched '[">= 0.10.0"]'
set_lock lopdf 0.10.0-rc.18
assert_silent "${FX}" "${PINNED_TODAY}" \
    "lopdf 0.10.0-rc.18 sorts below an injected >= 0.10.0: still vulnerable, green"

fresh empty-patched
set_lock tokio-tar 99.0.0
assert_silent "${FX}" "${PINNED_TODAY}" "patched = [] on a vulnerability row is skipped, not failed"

# --- Idempotency: two runs on the same tree give the same result ------------

fresh idempotent
set_field RUSTSEC-2026-0187 review_date '"2026-12-12"'
ASSERTIONS=$((ASSERTIONS + 1))
BEFORE_FX="$(tree_sums "${FX}")"
run_guard "${FX}" "${PINNED_TODAY}"
FIRST_OUTPUT="${LAST_OUTPUT}"
FIRST_STATUS="${LAST_STATUS}"
run_guard "${FX}" "${PINNED_TODAY}"
AFTER_FX="$(tree_sums "${FX}")"
if [ "${FIRST_OUTPUT}" = "${LAST_OUTPUT}" ] && [ "${FIRST_STATUS}" -eq "${LAST_STATUS}" ] \
    && [ "${BEFORE_FX}" = "${AFTER_FX}" ]; then
    echo "PASS (idempotent): two runs give the same status and output and change no file"
else
    echo "FAIL: two runs on the same tree differ, or the guard changed a file"
    echo "${FIRST_OUTPUT}" | sed 's/^/  | first: /'
    echo "${LAST_OUTPUT}" | sed 's/^/  | second: /'
    FAILED=$((FAILED + 1))
fi

# --- The real tree ----------------------------------------------------------

assert_silent "${WORKSPACE_ROOT}" "${PINNED_TODAY}" \
    "the real register passes with the clock pinned to ${PINNED_TODAY}" "all clauses satisfied"

# --- The real input files must never be mutated by this test. ---------------
ASSERTIONS=$((ASSERTIONS + 1))
AFTER_SUMS="$(real_sums)"
if [ -n "${BEFORE_SUMS}" ] && [ "${BEFORE_SUMS}" = "${AFTER_SUMS}" ]; then
    echo "PASS (no mutation): the real input files are byte-identical before and after"
else
    echo "FAIL: a real input file was mutated by this test run (or none were found)"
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

#!/usr/bin/env bash
# coverage_test.sh
#
# Committed regression harness for the coverage report's lifetime (Phase 70,
# CIREL-11): `lcov.info` may exist, and CI may upload it, only when the run that
# is finishing wrote it. Three things are pinned:
#
#   1. scripts/coverage.sh removes an earlier report before it does anything
#      else, so a failed run leaves nothing behind.
#   2. `lcov.info` is not tracked, so a checkout does not arrive with one.
#   3. The `if:` of ci.yml's `Upload coverage to Codecov` step, parsed from the
#      workflow and evaluated over a table of runs.
#
# The script cases never run scripts/coverage.sh in the real tree: each copies it
# into a scratch tree with stubbed `cargo`, `redis-cli` and `curl` first on
# PATH, so a developer's own report survives and nothing is compiled. Scratch
# files live under one `mktemp -d` directory removed on exit.
#
# Usage:  ./tests/scripts/coverage_test.sh
#         Or via `make test-shell-guards`.
# Exit:   0 if every assertion passes; non-zero otherwise.

# Fixture text quotes workflow expressions (`${{ }}`) on purpose.
# shellcheck disable=SC2016

set -uo pipefail

WORKSPACE_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
SCRIPT="${WORKSPACE_ROOT}/scripts/coverage.sh"
WORKFLOW="${WORKSPACE_ROOT}/.github/workflows/ci.yml"

if [ ! -f "${SCRIPT}" ] || [ ! -f "${WORKFLOW}" ]; then
    echo "ERROR: ${SCRIPT} or ${WORKFLOW} not found" >&2
    exit 1
fi

SCRATCH="$(mktemp -d "${TMPDIR:-/tmp}/coverage-test.XXXXXX")"
cleanup() {
    rm -rf "${SCRATCH}"
}
trap cleanup EXIT

FAILED=0
ASSERTIONS=0

# The real files this run must leave alone, the developer's report included.
real_sums() {
    local f
    for f in "${SCRIPT}" "${WORKFLOW}" "${WORKSPACE_ROOT}/lcov.info"; do
        if [ -f "${f}" ]; then
            cksum "${f}"
        else
            echo "absent ${f}"
        fi
    done
}
BEFORE_SUM="$(real_sums)"

# check DESC OK DETAIL -> counts one assertion; OK is 0 for a pass.
check() {
    ASSERTIONS=$((ASSERTIONS + 1))
    if [ "$2" -eq 0 ]; then
        echo "PASS: $1"
    else
        echo "FAIL: $1"
        printf '%s\n' "$3" | sed 's/^/  | /'
        FAILED=$((FAILED + 1))
    fi
}

# --- The script, in a scratch tree -------------------------------------------

OLD_REPORT='SF:old/report.rs'
NEW_REPORT='SF:new/report.rs'

# stub NAME BODY -> an executable stub NAME in the fixture's stub directory.
stub() {
    printf '#!/usr/bin/env bash\n%s\n' "$2" >"${FX}/stubs/$1"
    chmod +x "${FX}/stubs/$1"
}

# fresh NAME CARGO_BODY SERVICES_EXIT -> a scratch tree $FX holding a copy of the
# script, an earlier lcov.info, a `cargo` that records that it ran and then runs
# CARGO_BODY, and service probes that exit SERVICES_EXIT.
fresh() {
    FX="${SCRATCH}/$1"
    mkdir -p "${FX}/scripts" "${FX}/stubs"
    cp "${SCRIPT}" "${FX}/scripts/coverage.sh"
    printf '%s\n' "${OLD_REPORT}" >"${FX}/lcov.info"
    stub cargo "touch \"${FX}/cargo.ran\"
$2"
    stub redis-cli "exit $3"
    stub curl "exit $3"
}

# run_script -> sets $LAST_OUTPUT, $LAST_STATUS and $REPORT (the file's content,
# or `<none>` when it does not exist).
run_script() {
    LAST_OUTPUT="$(env -u COVERAGE_FLOOR PATH="${FX}/stubs:${PATH}" \
        TEST_REDIS_HOST=stub TEST_REDIS_PORT=1 TEST_MINIO_ENDPOINT=stub:1 \
        bash "${FX}/scripts/coverage.sh" 2>&1)"
    LAST_STATUS=$?
    if [ -e "${FX}/lcov.info" ]; then
        REPORT="$(cat "${FX}/lcov.info")"
    else
        REPORT='<none>'
    fi
}

# expect_run DESC STATUS REPORT CARGO_RAN(yes|no)
expect_run() {
    local ran=no
    run_script
    [ -e "${FX}/cargo.ran" ] && ran=yes
    [ "${LAST_STATUS}" -eq "$2" ] && [ "${REPORT}" = "$3" ] && [ "${ran}" = "$4" ]
    check "$1" $? "wanted exit $2, lcov.info '$3', cargo ran: $4
got    exit ${LAST_STATUS}, lcov.info '${REPORT}', cargo ran: ${ran}
${LAST_OUTPUT}"
}

fresh compile-error 'exit 101' 0
expect_run "a run that fails before its report leaves no lcov.info" 101 '<none>' yes

fresh no-services 'exit 0' 1
expect_run "unreachable services leave no lcov.info and cargo never runs" 1 '<none>' no

fresh passing "printf '%s\n' '${NEW_REPORT}' >lcov.info; exit 0" 0
expect_run "a passing run leaves its own report" 0 "${NEW_REPORT}" yes

fresh below-floor "printf '%s\n' '${NEW_REPORT}' >lcov.info; exit 1" 0
expect_run "a run below the floor keeps its own report" 1 "${NEW_REPORT}" yes

# --- The tree ----------------------------------------------------------------

tracked="$(git -C "${WORKSPACE_ROOT}" ls-files lcov.info 2>&1)"
status=$?
untracked=1
if [ "${status}" -eq 0 ] && [ -z "${tracked}" ]; then untracked=0; fi
check "lcov.info is not tracked" "${untracked}" "git ls-files exit ${status}: ${tracked}"

ignored="$(git -C "${WORKSPACE_ROOT}" check-ignore lcov.info 2>&1)"
is_ignored=1
if [ "${ignored}" = "lcov.info" ]; then is_ignored=0; fi
check "lcov.info is ignored by git" "${is_ignored}" "git check-ignore printed: ${ignored}"

# --- The upload step's condition ---------------------------------------------

# check_condition WORKFLOW -> parses the upload step's `if:` and evaluates it
# over the table of runs. Exit 0 only when every row is right; an unknown token,
# a missing step or a condition without a status function fails.
check_condition() {
    python3 - "$1" <<'PY'
import re
import sys

import yaml

STEP = "Upload coverage to Codecov"
REPO = "owner/repo"

with open(sys.argv[1], encoding="utf-8") as handle:
    workflow = yaml.safe_load(handle)
steps = [
    step
    for step in workflow.get("jobs", {}).get("coverage", {}).get("steps", [])
    if step.get("name") == STEP
]
if len(steps) != 1:
    sys.exit(f"MISSING_STEP: {len(steps)} steps named '{STEP}' in job 'coverage'")

text = str(steps[0].get("if", "")).strip()
if text.startswith("${{") and text.endswith("}}"):
    text = text[3:-2].strip()

# Every token the condition may use. `!` is read only as `!cancelled()`, so it
# cannot bind differently here than on a runner.
TOKENS = [
    ("space", r"\s+"),
    ("actor", r"github\.actor"),
    ("event", r"github\.event_name"),
    ("head", r"github\.event\.pull_request\.head\.repo\.full_name"),
    ("repo", r"github\.repository"),
    ("report", r"hashFiles\('lcov\.info'\)"),
    ("not_cancelled", r"!\s*cancelled\(\)"),
    ("cancelled", r"cancelled\(\)"),
    ("always", r"always\(\)"),
    ("string", r"'[^']*'"),
    ("op", r"!=|==|&&|\|\||\(|\)"),
]
pattern = re.compile("|".join(f"(?P<{name}>{expr})" for name, expr in TOKENS))

tokens = []
position = 0
while position < len(text):
    match = pattern.match(text, position)
    if match is None:
        sys.exit(f"UNKNOWN_TOKEN: {text[position:]!r}")
    position = match.end()
    if match.lastgroup != "space":
        tokens.append((match.lastgroup, match.group()))

if not {"not_cancelled", "cancelled", "always"} & {kind for kind, _ in tokens}:
    sys.exit(
        "NO_STATUS_FUNCTION: GitHub would imply success() and drop the report "
        "of a run that failed the floor"
    )


def evaluate(run):
    values = {
        "actor": repr(run["actor"]),
        "event": repr(run["event"]),
        "head": repr(run["head"]),
        "repo": repr(REPO),
        "report": repr("0f1e2d" if run["report"] else ""),
        "not_cancelled": repr(not run["cancelled"]),
        "cancelled": repr(run["cancelled"]),
        "always": "True",
    }
    operators = {"&&": "and", "||": "or"}
    source = " ".join(
        values.get(kind, operators.get(token, token)) for kind, token in tokens
    )
    return bool(eval(source, {"__builtins__": {}}, {}))


PUSH = {"event": "push", "actor": "someone", "head": None, "report": True, "cancelled": False}
PR = dict(PUSH, event="pull_request", head=REPO)
TABLE = [
    ("push with a report", PUSH, True),
    ("push with a report after a failed earlier step", PUSH, True),
    ("push that wrote no report", dict(PUSH, report=False), False),
    ("cancelled push with a report", dict(PUSH, cancelled=True), False),
    ("same-repository pull request", PR, True),
    ("fork pull request", dict(PR, head="fork/repo"), False),
    ("Dependabot pull request", dict(PR, actor="dependabot[bot]"), False),
]

wrong = 0
for name, run, expected in TABLE:
    got = evaluate(run)
    if got != expected:
        wrong += 1
    verdict = "ok" if got == expected else "WRONG_ROW"
    print(f"{verdict}: {name}: {'runs' if got else 'skips'}, wanted {'runs' if expected else 'skips'}")
sys.exit(1 if wrong else 0)
PY
}

# fixture NAME STEP_NAME CONDITION -> a workflow whose coverage job has one step.
fixture() {
    printf 'jobs:\n  coverage:\n    steps:\n      - name: %s\n        if: >-\n          %s\n        uses: codecov/codecov-action@v5\n' \
        "$2" "$3" >"${SCRATCH}/$1.yml"
}

# condition_fires NAME DESC NEEDLE... -> the check fails on the fixture and every
# NEEDLE appears.
condition_fires() {
    local name="$1" desc="$2" output status needle ok=0
    shift 2
    output="$(check_condition "${SCRATCH}/${name}.yml" 2>&1)"
    status=$?
    [ "${status}" -ne 0 ] || ok=1
    for needle in "$@"; do
        grep -qF -- "${needle}" <<<"${output}" || ok=1
    done
    check "${desc}" "${ok}" "exit ${status}
${output}"
}

FORK_CLAUSES="github.actor != 'dependabot[bot]' && (github.event_name != 'pull_request' || github.event.pull_request.head.repo.full_name == github.repository)"
STEP_NAME='Upload coverage to Codecov'

fixture pre-fix "${STEP_NAME}" "\${{ always() && ${FORK_CLAUSES} }}"
condition_fires pre-fix "the check fires on the pre-fix condition" \
    "WRONG_ROW: push that wrote no report: runs" \
    "WRONG_ROW: cancelled push with a report: runs"

fixture no-status "${STEP_NAME}" "\${{ hashFiles('lcov.info') != '' && ${FORK_CLAUSES} }}"
condition_fires no-status "the check fires on a condition with no status function" \
    "NO_STATUS_FUNCTION"

fixture unknown "${STEP_NAME}" "\${{ !cancelled() && env.SKIP != 'true' }}"
condition_fires unknown "the check fires on an unknown token" "UNKNOWN_TOKEN"

fixture renamed 'Upload something else' "\${{ !cancelled() }}"
condition_fires renamed "the check fires when the step is missing" "MISSING_STEP"

output="$(check_condition "${WORKFLOW}" 2>&1)"
status=$?
check "ci.yml uploads only this run's own report (${STEP_NAME})" "${status}" "${output}"

# --- This run changed nothing real -------------------------------------------

AFTER_SUM="$(real_sums)"
[ "${BEFORE_SUM}" = "${AFTER_SUM}" ]
check "coverage.sh, ci.yml and any real lcov.info are unchanged by this run" $? \
    "before: ${BEFORE_SUM}
after:  ${AFTER_SUM}"

echo
if [ "${FAILED}" -ne 0 ]; then
    echo "FAILED: ${FAILED} of ${ASSERTIONS} assertion(s) failed"
    exit 1
fi
echo "OK: all ${ASSERTIONS} assertions passed"

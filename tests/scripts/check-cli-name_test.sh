#!/usr/bin/env bash
# check-cli-name_test.sh
#
# Committed regression harness for scripts/check-cli-name.sh (Phase 70, DOCS-11,
# D-10, D-22). Same house pattern as check-env-mutation_test.sh: every fixture is
# built under one `mktemp -d` scratch directory removed on exit, and the guard is
# pointed at a fixture through the test-only CLI_NAME_ROOT seam.
#
# Failing cases are asserted FIRST ("prove it fails"), then the silent cases, the
# real tree, and last a checksum assertion that this run changed no tracked file.
#
# Usage:  ./tests/scripts/check-cli-name_test.sh
#         Or via `make test-shell-guards`.
# Exit:   0 if every assertion passes; non-zero otherwise.

set -uo pipefail

WORKSPACE_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
GUARD="${WORKSPACE_ROOT}/scripts/check-cli-name.sh"

if [ ! -f "${GUARD}" ]; then
    echo "ERROR: guard script not found at ${GUARD}" >&2
    exit 1
fi

SCRATCH="$(mktemp -d "${TMPDIR:-/tmp}/check-cli-name-test.XXXXXX")"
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

# put FILE TEXT -> writes TEXT (may span lines) as the content of FILE, relative
# to $FX.
put() {
    mkdir -p "$(dirname "${FX}/$1")"
    printf '%s\n' "$2" >"${FX}/$1"
}

# put_bin NAME [VARIANT...] -> writes a fixture src/bin/paladin-cli.rs whose clap
# command name is NAME and whose Commands enum holds the VARIANTs.
put_bin() {
    local name="$1"
    shift
    {
        printf '%s\n' \
            '#[derive(Parser)]' \
            "#[command(name = \"${name}\")]" \
            '#[command(version, about = "fixture", long_about = None)]' \
            'struct Cli {' \
            '    #[command(subcommand)]' \
            '    command: Commands,' \
            '}' \
            '' \
            '#[derive(Subcommand)]' \
            'enum Commands {'
        local variant
        for variant in "$@"; do
            printf '%s\n' \
                "    /// ${variant} operations" \
                "    ${variant} {" \
                '        #[arg(long)]' \
                '        flag: bool,' \
                '    },'
        done
        printf '%s\n' '}'
    } >"${FX}/src/bin/paladin-cli.rs"
}

# fresh NAME -> a new fixture root holding every scanned location, each with
# clean content; $FX is set to it.
fresh() {
    FX="${SCRATCH}/$1"
    mkdir -p "${FX}/src/bin" "${FX}/src/application/cli" "${FX}/docs/src" \
        "${FX}/examples" "${FX}/k8s" "${FX}/crates/x"
    put README.md '# Fixture'
    put crates/x/README.md '# Crate x'
    put docs/src/page.md '# Page'
    put examples/demo.rs 'fn main() {}'
    put k8s/deployment.yaml 'kind: Deployment'
    put src/application/cli/mod.rs '//! CLI'
    put_bin paladin-cli Agent Features SetupCheck Eval Run
}

# run_guard ROOT -> sets $LAST_OUTPUT and $LAST_STATUS.
run_guard() {
    LAST_OUTPUT="$(CLI_NAME_ROOT="$1" "${GUARD}" 2>&1)"
    LAST_STATUS=$?
}

# assert_exit DESC CODE [NEEDLE...] -> running the guard on $FX exits exactly
# CODE and every NEEDLE appears in the output.
assert_exit() {
    local desc="$1" code="$2"
    shift 2
    ASSERTIONS=$((ASSERTIONS + 1))
    run_guard "${FX}"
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

# assert_line_count DESC PREFIX COUNT -> exactly COUNT output lines hold PREFIX.
assert_line_count() {
    local desc="$1" prefix="$2" count="$3"
    ASSERTIONS=$((ASSERTIONS + 1))
    run_guard "${FX}"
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

# --- CLI_NAME: failing cases first ------------------------------------------

fresh docs-page
put docs/src/page.md '# Page

```bash
paladin agent run -c agent.yaml
```'
assert_exit "a bare command in docs/src" 1 "CLI_NAME: docs/src/page.md:4"

fresh example-file
put examples/demo.yaml '# Usage:
#   paladin agent run -c demo.yaml'
assert_exit "a bare command in examples/" 1 "CLI_NAME: examples/demo.yaml:2"

fresh cli-string
put src/application/cli/mod.rs 'pub fn hint() {
    println!("run paladin setup-check first");
}'
assert_exit "a bare command in a CLI string" 1 "CLI_NAME: src/application/cli/mod.rs:2"

fresh readmes
put README.md 'Run `paladin features`.'
put crates/x/README.md 'Run `paladin features`.'
assert_exit "a bare command in README.md and a crate README" 1 \
    "CLI_NAME: README.md:1" "CLI_NAME: crates/x/README.md:1"

fresh k8s-and-bin
put k8s/deployment.yaml '# check with: paladin setup-check'
printf '%s\n' '// see paladin features' >>"${FX}/src/bin/paladin-cli.rs"
assert_exit "a bare command in k8s/ and in the binary source" 1 \
    "CLI_NAME: k8s/deployment.yaml:1" "CLI_NAME: src/bin/paladin-cli.rs:"

fresh version-flag
put docs/src/page.md 'paladin --version
paladin --help'
assert_exit "bare --version and --help" 1 \
    "CLI_NAME: docs/src/page.md:1" "CLI_NAME: docs/src/page.md:2"

fresh bin-flag
put examples/demo.rs '//! cargo run --bin paladin --features cli -- eval run'
assert_exit "cargo run --bin paladin ... -- eval run" 1 "CLI_NAME: examples/demo.rs:1"

fresh tab-and-nbsp
printf 'paladin\tagent run\npaladin\xc2\xa0agent run\n' >"${FX}/docs/src/page.md"
assert_exit "a tab and a non-breaking space between the words" 1 \
    "CLI_NAME: docs/src/page.md:1" "CLI_NAME: docs/src/page.md:2"

fresh new-subcommand-unused
put docs/src/page.md 'paladin brand-new-thing --x'
assert_exit "a word the enum does not declare is not a subcommand" 0 "OK:"

put_bin paladin-cli Agent BrandNewThing
assert_exit "a subcommand added only to the Commands enum is covered" 1 \
    "CLI_NAME: docs/src/page.md:1"

fresh every-finding
put docs/src/page.md 'paladin agent run
paladin features
paladin eval run'
assert_line_count "every finding is printed, one line each" "FAIL: CLI_NAME:" 3

# --- COMMAND_NAME -----------------------------------------------------------

fresh command-name
put_bin paladin Agent Features
assert_exit "a clap command name other than paladin-cli" 1 "COMMAND_NAME"

fresh command-name-absent
put_bin paladin-cli Agent
sed -i '/name = /d' "${FX}/src/bin/paladin-cli.rs"
assert_exit "no clap command name at all" 1 "COMMAND_NAME"

# --- SUBCOMMANDS_UNREADABLE and ZERO_FILES ----------------------------------

fresh enum-missing
put src/bin/paladin-cli.rs '#[command(name = "paladin-cli")]
struct Cli {}'
assert_exit "a missing Commands enum" 2 "SUBCOMMANDS_UNREADABLE"

fresh enum-empty
put_bin paladin-cli
assert_exit "a Commands enum with no variant" 2 "SUBCOMMANDS_UNREADABLE"

fresh bin-missing
rm "${FX}/src/bin/paladin-cli.rs"
assert_exit "a missing binary source" 2 "SUBCOMMANDS_UNREADABLE"

fresh no-files
rm -rf "${FX}/README.md" "${FX}/crates" "${FX}/docs" "${FX}/examples" "${FX}/k8s" \
    "${FX}/src/application"
assert_exit "no file to scan" 2 "ZERO_FILES"

fresh no-docs-root
rm -rf "${FX}/docs"
assert_exit "a required root with no file, so a moved docs tree cannot pass" 2 \
    "ZERO_FILES: docs/src"

# --- Silent cases -----------------------------------------------------------

fresh clean
assert_exit "a clean tree" 0 "OK:" "5 subcommands"

fresh legitimate
put docs/src/page.md 'kubectl logs -n paladin run-1
cargo run --bin paladin --features cli
paladin --config x.yml
paladin-cli agent run
cargo run --bin paladin-cli --features cli -- eval run
use paladin::application;
A Paladin agent run.
the basic_paladin agent and my-paladin features
paladin agents and paladin runner'
assert_exit "the daemon binary, a namespace, the crate and the word are untouched" 0 "OK:"

fresh history
put CHANGELOG.md 'paladin agent run'
put MIGRATION.md 'paladin agent run'
put tests/cli/x.rs '// paladin agent run'
assert_exit "release history and tests/ are out of scope" 0 "OK:"

# --- The real tree ----------------------------------------------------------

FX="${WORKSPACE_ROOT}"
assert_exit "the real tree is clean" 0 "OK:" "13 subcommands" "command name paladin-cli"

# --- Usage ------------------------------------------------------------------

ASSERTIONS=$((ASSERTIONS + 1))
"${GUARD}" --fix >/dev/null 2>&1
STATUS=$?
if [ "${STATUS}" -ne 2 ]; then
    echo "FAIL: an argument should exit 2 (got ${STATUS})"
    FAILED=$((FAILED + 1))
else
    echo "PASS (exit 2): an argument is a usage error"
fi

# --- This run changed nothing -----------------------------------------------

ASSERTIONS=$((ASSERTIONS + 1))
if [ "$(real_sums)" != "${BEFORE_SUMS}" ]; then
    echo "FAIL: tracked files changed during the harness run"
    FAILED=$((FAILED + 1))
else
    echo "PASS: no tracked file changed"
fi

echo "---"
echo "${ASSERTIONS} assertion(s), ${FAILED} failure(s)"
if [ "${FAILED}" -ne 0 ]; then
    exit 1
fi

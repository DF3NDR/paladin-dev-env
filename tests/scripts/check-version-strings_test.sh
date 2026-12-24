#!/usr/bin/env bash
# check-version-strings_test.sh
#
# Committed regression harness for scripts/check-version-strings.sh
# (Phase 54, FIRST-03, D-06..D-12). Mirrors the house pattern used by
# tests/scripts/check-dependency-allowlist_test.sh: every fixture tree is
# built under a single `mktemp -d` scratch directory removed on exit via a
# trap, and the guard is pointed at a fixture through the test-only
# VERSION_STRINGS_ROOT seam (the guard itself takes no argument).
#
# Every case starts from `make_tree`, a current fixture tree at workspace
# version 1.2.3 on which the guard passes, and changes exactly one thing.
# Failing cases are asserted FIRST ("prove it fails"), then the passing cases,
# then the real tree, and last a checksum assertion that this run never
# mutated the real scanned files.
#
# Usage:  ./tests/scripts/check-version-strings_test.sh
#         Or via `make test-shell-guards`.
# Exit:   0 if every assertion passes; non-zero otherwise, with a report of
#         which assertion(s) failed.

set -uo pipefail

WORKSPACE_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
GUARD="${WORKSPACE_ROOT}/scripts/check-version-strings.sh"

if [ ! -f "${GUARD}" ]; then
    echo "ERROR: guard script not found at ${GUARD}" >&2
    exit 1
fi

SCRATCH="$(mktemp -d "${TMPDIR:-/tmp}/check-version-strings-test.XXXXXX")"
cleanup() {
    rm -rf "${SCRATCH}"
}
trap cleanup EXIT

FAILED=0
ASSERTIONS=0

# Checksums of the real scanned files, to prove the run never mutates them.
real_sums() {
    (
        cd "${WORKSPACE_ROOT}" || exit 1
        find README.md crates/*/README.md docs/src k8s crates/paladin-web/openapi.json \
            -type f 2>/dev/null | LC_ALL=C sort | xargs cksum
    )
}
BEFORE_SUMS="$(real_sums)"

# make_tree DIR -> a current fixture tree at workspace version 1.2.3. The
# manifests form a workspace `cargo metadata --no-deps --offline` can read
# (members with an edition and a target), because the guard takes the feature
# names from cargo. Tables that precede [package] in a manifest do so on purpose:
# a case that appends a line to the manifest must still land in [package].
make_tree() {
    local d="$1"
    mkdir -p "${d}/crates/paladin-core" "${d}/crates/paladin-llm" "${d}/crates/paladin-web" \
        "${d}/docs/src/api-reference" "${d}/docs/src/user-guides" "${d}/k8s/server"
    printf '%s\n' '[workspace]' 'members = ["crates/*"]' '' '[workspace.package]' 'version = "1.2.3"' \
        'rust-version = "1.88"' '' '[features]' 'full = []' 'llm-anthropic = []' '' '[package]' \
        'name = "paladin-ai"' 'version = "1.2.3"' 'edition = "2021"' >"${d}/Cargo.toml"
    printf '%s\n' '[package]' 'name = "paladin-ai-core"' 'edition = "2021"' 'version.workspace = true' \
        'rust-version.workspace = true' >"${d}/crates/paladin-core/Cargo.toml"
    # A member with no rust-version at all (crates/doc-examples) is not a site.
    mkdir -p "${d}/crates/doc-examples"
    printf '%s\n' '[package]' 'name = "doc-examples"' 'edition = "2021"' 'version = "0.0.0"' \
        >"${d}/crates/doc-examples/Cargo.toml"
    printf '%s\n' '[features]' 'openai = []' '' '[package]' 'name = "paladin-llm"' 'edition = "2021"' \
        'version.workspace = true' >"${d}/crates/paladin-llm/Cargo.toml"
    printf '%s\n' '[package]' 'name = "paladin-web"' 'edition = "2021"' 'version.workspace = true' \
        >"${d}/crates/paladin-web/Cargo.toml"
    local target
    for target in . crates/paladin-core crates/doc-examples crates/paladin-llm crates/paladin-web; do
        mkdir -p "${d}/${target}/src"
        : >"${d}/${target}/src/lib.rs"
    done
    printf '# paladin-ai\n\n[![MSRV](https://img.shields.io/badge/rust-1.88%%2B-orange.svg)](https://www.rust-lang.org)\n\n```toml\npaladin-ai = "1.2.3"\n```\n\nCurrent version: **1.2.3**.\n' \
        >"${d}/README.md"
    printf '# paladin-llm\n\n```toml\npaladin-llm = "1.2.3"\n```\n' \
        >"${d}/crates/paladin-llm/README.md"
    printf '# Guide\n\n- Rust 1.88 or later\n\n| Flag | Enables |\n|------|---------|\n| `openai` | x |\n\n```toml\npaladin-llm = { version = "1.2.3", features = ["openai"] }\n```\n' \
        >"${d}/docs/src/guide.md"
    printf '# Migration guide\n\n```toml\npaladin-ai = "0.4"\n```\n' \
        >"${d}/docs/src/api-reference/migration-guide.md"
    printf 'apiVersion: apps/v1\nkind: Deployment\nmetadata:\n  labels:\n    version: v1.2.3\nspec:\n  containers:\n    - name: s\n      image: paladin-server:1.2.3\n' \
        >"${d}/k8s/server/deployment.yaml"
    # The CI workflow: a msrv job at the MSRV and an unrelated job on other
    # toolchains that the MSRV classes must ignore.
    mkdir -p "${d}/.github/workflows"
    printf '%s\n' 'name: CI' 'on: push' 'jobs:' '  test:' '    name: Test (Rust 1.97)' \
        '    runs-on: ubuntu-latest' '    steps:' '      - uses: dtolnay/rust-toolchain@stable' \
        '      - uses: dtolnay/rust-toolchain@1.80' \
        '  msrv:' '    name: MSRV (Rust 1.88)' '    runs-on: ubuntu-latest' '    env:' \
        '      RUSTUP_TOOLCHAIN: "1.88"' '    steps:' \
        '      - name: Checkout code' '        uses: actions/checkout@v5' \
        '      - name: Install Rust 1.88 toolchain' '        uses: dtolnay/rust-toolchain@1.88' \
        '      - name: Rust cache' '        uses: Swatinem/rust-cache@v2' '        with:' \
        '          key: msrv-1.88' '      - run: cargo check --workspace' \
        >"${d}/.github/workflows/ci.yml"
    # Build-toolchain images and the pinned dev toolchain: floor, not equality.
    printf 'FROM rust:1.93-slim-bookworm AS builder\nRUN true\nFROM debian:12-slim\n' >"${d}/Dockerfile"
    mkdir -p "${d}/.devcontainer"
    printf 'FROM rust:1.97.1-slim-bookworm\n' >"${d}/.devcontainer/Dockerfile.dev"
    printf '[toolchain]\nchannel = "1.97.1"\n' >"${d}/rust-toolchain.toml"
    printf '{\n  "openapi": "3.1.0",\n  "info": {\n    "title": "x",\n    "version": "1.2.3"\n  }\n}\n' \
        >"${d}/crates/paladin-web/openapi.json"
}

# set_msrv V -> moves every MSRV literal of the current fixture from 1.88 to V.
set_msrv() {
    replace_in Cargo.toml 'rust-version = "1.88"' "rust-version = \"$1\""
    replace_in README.md 'rust-1.88%2B' "rust-$1%2B"
    replace_in docs/src/guide.md 'Rust 1.88 or later' "Rust $1 or later"
    replace_in .github/workflows/ci.yml '1.88' "$1"
}

# fresh NAME -> builds SCRATCH/NAME and sets $FX to it.
fresh() {
    FX="${SCRATCH}/$1"
    make_tree "${FX}"
}

# plant FILE TEXT -> appends TEXT as a new last line of FILE (relative to $FX)
# and sets $PLANT_LINE to its 1-based line number.
plant() {
    printf '%s\n' "$2" >>"${FX}/$1"
    PLANT_LINE="$(wc -l <"${FX}/$1" | tr -d ' ')"
}

# replace_in FILE OLD NEW -> replaces every literal OLD with NEW in FILE
# (relative to $FX).
replace_in() {
    local content
    content="$(<"${FX}/$1")"
    printf '%s\n' "${content//"$2"/"$3"}" >"${FX}/$1"
}

# line_of FILE TEXT -> 1-based number of the first line of FILE (relative to
# $FX) containing the literal TEXT.
line_of() {
    grep -nF -- "$2" "${FX}/$1" | head -n1 | cut -d: -f1
}

# tree_sums DIR -> checksums of every file under DIR, for the no-mutation case.
tree_sums() {
    (cd "$1" && find . -type f | LC_ALL=C sort | xargs cksum)
}

# run_guard ROOT -> sets $LAST_OUTPUT and $LAST_STATUS
run_guard() {
    LAST_OUTPUT="$(VERSION_STRINGS_ROOT="$1" "${GUARD}" 2>&1)"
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

# assert_absent DESC NEEDLE -> the output of the last run_guard does not hold NEEDLE.
assert_absent() {
    ASSERTIONS=$((ASSERTIONS + 1))
    if grep -qF -- "$2" <<<"${LAST_OUTPUT}"; then
        echo "FAIL: output for '$1' must not contain: $2"
        echo "${LAST_OUTPUT}" | sed 's/^/  | /'
        FAILED=$((FAILED + 1))
        return
    fi
    echo "PASS (absent): $1"
}

# --- Failing cases first (class 1: Cargo pins) ------------------------------

fresh stale-short-pin
plant docs/src/guide.md 'paladin-ai = "0.5"'
assert_fire "${FX}" "stale paladin-ai pin in docs/src/guide.md names file:line and both versions" \
    "docs/src/guide.md:${PLANT_LINE}: found '0.5', want '1.2.3'"

fresh stale-bare
plant docs/src/guide.md 'paladin-llm = "1.2.2"'
assert_fire "${FX}" "bare pin paladin-llm = \"1.2.2\"" \
    "docs/src/guide.md:${PLANT_LINE}: found '1.2.2', want '1.2.3'"

fresh stale-inline
plant docs/src/guide.md 'paladin-llm = { version = "1.2.2", features = ["openai"] }'
assert_fire "${FX}" "inline table with a stale version" \
    "docs/src/guide.md:${PLANT_LINE}: found '1.2.2', want '1.2.3'"

fresh stale-alias
plant docs/src/guide.md 'paladin-core = { package = "paladin-ai-core", version = "1.2.2" }'
assert_fire "${FX}" "alias line whose package = value is a workspace name" \
    "docs/src/guide.md:${PLANT_LINE}: found '1.2.2', want '1.2.3'"

fresh stale-multiline
plant docs/src/guide.md 'paladin-ai = { version = "1.2.2", features = ['
plant docs/src/guide.md '    "llm-anthropic",'
plant docs/src/guide.md '] }'
assert_fire "${FX}" "multi-line inline table: the opening line is checked" \
    "docs/src/guide.md:$((PLANT_LINE - 2)): found '1.2.2', want '1.2.3'"

fresh stale-rustdoc
plant docs/src/guide.md '//! paladin-ai = "1.2.2"'
assert_fire "${FX}" "a //! line inside a rust fence" \
    "docs/src/guide.md:${PLANT_LINE}: found '1.2.2', want '1.2.3'"

fresh stale-short-form
plant docs/src/guide.md 'paladin-ai = "1.2"'
assert_fire "${FX}" "the short form \"1.2\" for a 1.2.3 workspace" \
    "docs/src/guide.md:${PLANT_LINE}: found '1.2', want '1.2.3'"

fresh stale-nonexempt
plant docs/src/user-guides/x.md 'paladin-ai = "0.4"'
assert_fire "${FX}" "the exempt file's content in a scanned file fails" \
    "docs/src/user-guides/x.md:${PLANT_LINE}: found '0.4', want '1.2.3'"

# A tree holding only Cargo.toml scanned nothing: a named failure, never a pass.
mkdir -p "${SCRATCH}/zero-files"
printf '[package]\nname = "paladin-ai"\nversion = "1.2.3"\n' >"${SCRATCH}/zero-files/Cargo.toml"
assert_fire "${SCRATCH}/zero-files" "a tree with zero scannable files fails ZERO_FILES" \
    "ZERO_FILES"

# --- Failing cases (classes 2-4, named failures, edges) ---------------------

fresh stale-current-version
replace_in README.md 'Current version: **1.2.3**.' 'Current version: **1.2.2**.'
assert_fire "${FX}" "class 2: a stale Current version line in README.md" \
    "README.md:$(line_of README.md 'Current version:'): found '1.2.2', want '1.2.3'"

fresh stale-k8s-label
replace_in k8s/server/deployment.yaml 'version: v1.2.3' 'version: v1.2.2'
assert_fire "${FX}" "class 3: a stale k8s version label" \
    "k8s/server/deployment.yaml:$(line_of k8s/server/deployment.yaml 'version: v1.2.2'): found '1.2.2', want '1.2.3'"

fresh stale-k8s-image
replace_in k8s/server/deployment.yaml 'image: paladin-server:1.2.3' 'image: paladin-server:1.2.2'
assert_fire "${FX}" "class 3: a stale paladin-server image tag" \
    "k8s/server/deployment.yaml:$(line_of k8s/server/deployment.yaml 'image: paladin-server'): found '1.2.2', want '1.2.3'"

fresh stale-k8s-registry-image
plant k8s/server/deployment.yaml '    - image: example.com/team/paladin:1.2.2'
assert_fire "${FX}" "class 3: a stale paladin tag behind a registry path" \
    "k8s/server/deployment.yaml:${PLANT_LINE}: found '1.2.2', want '1.2.3'"

fresh stale-openapi
replace_in crates/paladin-web/openapi.json '"version": "1.2.3"' '"version": "1.2.2"'
assert_fire "${FX}" "class 4: a stale openapi.json info.version" \
    "crates/paladin-web/openapi.json:$(line_of crates/paladin-web/openapi.json '"version"'): found '1.2.2', want '1.2.3'"

fresh stale-crate-readme
plant crates/paladin-llm/README.md 'paladin-llm = "1.2.2"'
assert_fire "${FX}" "a stale pin in a crates/*/README.md" \
    "crates/paladin-llm/README.md:${PLANT_LINE}: found '1.2.2', want '1.2.3'"

fresh image-v-prefixed
replace_in k8s/server/deployment.yaml 'image: paladin-server:1.2.3' 'image: paladin-server:v1.2.3'
assert_fire "${FX}" "an image tag must equal the version exactly (v1.2.3 fails)" \
    "found 'v1.2.3', want '1.2.3'"

fresh label-longer
replace_in k8s/server/deployment.yaml 'version: v1.2.3' 'version: v1.2.30'
assert_fire "${FX}" "a label v1.2.30 differs from 1.2.3 (no semver normalisation)" \
    "found '1.2.30', want '1.2.3'"

fresh label-prerelease
replace_in k8s/server/deployment.yaml 'version: v1.2.3' 'version: v1.2.3-rc.1'
assert_fire "${FX}" "a label v1.2.3-rc.1 differs from 1.2.3" \
    "found '1.2.3-rc.1', want '1.2.3'"

# Named, never-vacuous failures.
fresh no-current-version
printf '# paladin-ai\n\n```toml\npaladin-ai = "1.2.3"\n```\n' >"${FX}/README.md"
assert_fire "${FX}" "no Current version line anywhere gives CLASS_UNMATCHED for class 2" \
    "CLASS_UNMATCHED" "class 2"

fresh no-k8s-strings
printf 'apiVersion: apps/v1\nkind: Deployment\n' >"${FX}/k8s/server/deployment.yaml"
assert_fire "${FX}" "no k8s label or first-party tag gives CLASS_UNMATCHED for class 3" \
    "CLASS_UNMATCHED" "class 3"

fresh no-openapi
rm "${FX}/crates/paladin-web/openapi.json"
assert_fire "${FX}" "a missing openapi.json gives CLASS_UNMATCHED for class 4" \
    "CLASS_UNMATCHED" "class 4"

fresh no-pins
printf '# paladin-ai\n\nCurrent version: **1.2.3**.\n' >"${FX}/README.md"
printf '# Guide\n' >"${FX}/docs/src/guide.md"
printf '# paladin-llm\n' >"${FX}/crates/paladin-llm/README.md"
assert_fire "${FX}" "no Cargo pin anywhere gives CLASS_UNMATCHED for class 1" \
    "CLASS_UNMATCHED" "class 1"

fresh stale-exemption
rm "${FX}/docs/src/api-reference/migration-guide.md"
assert_fire "${FX}" "deleting the exempt file gives STALE_EXEMPTION" \
    "STALE_EXEMPTION" "docs/src/api-reference/migration-guide.md"

fresh no-version
printf '[package]\nname = "paladin-ai"\n' >"${FX}/Cargo.toml"
assert_fire "${FX}" "a root Cargo.toml with no [package].version gives NO_VERSION" \
    "NO_VERSION"

# --- MSRV literal classes (Phase 59, GATE-09) ---------------------------------
# The fixture's workspace.package.rust-version is "1.88"; its README badge and
# docs phrase state the same value. Each case below disagrees in one place.

fresh msrv-stale-badge
replace_in README.md 'rust-1.88%2B' 'rust-1.87%2B'
assert_fire "${FX}" "class 5: a README badge rust-1.87%2B against rust-version 1.88" \
    "MSRV_MISMATCH: README.md:$(line_of README.md 'rust-1.87%2B'): MSRV badge states 1.87, workspace rust-version is 1.88"

fresh msrv-stale-docs-phrase
replace_in docs/src/guide.md 'Rust 1.88 or later' 'Rust 1.80 or later'
assert_fire "${FX}" "class 5: a docs 'Rust 1.80 or later' phrase against rust-version 1.88" \
    "MSRV_MISMATCH: docs/src/guide.md:$(line_of docs/src/guide.md 'Rust 1.80 or later'): " \
    "states 1.80, workspace rust-version is 1.88"

fresh msrv-stale-prerequisites
plant README.md '**Prerequisites:** Rust ≥ 1.85 (edition 2024).'
assert_fire "${FX}" "class 5: a 'Rust ≥ 1.85' prerequisites line" \
    "MSRV_MISMATCH: README.md:${PLANT_LINE}: " "states 1.85, workspace rust-version is 1.88"

fresh msrv-stale-examples-readme
mkdir -p "${FX}/examples"
printf '# Examples\n\n- Rust 1.70 or later\n' >"${FX}/examples/README.md"
assert_fire "${FX}" "class 5: examples/README.md is scanned" \
    "MSRV_MISMATCH: examples/README.md:3: " "states 1.70, workspace rust-version is 1.88"

fresh msrv-source-missing
printf '[package]\nname = "paladin-ai"\nversion = "1.2.3"\n' >"${FX}/Cargo.toml"
assert_fire "${FX}" "no workspace.package.rust-version gives MSRV_SOURCE_MISSING" \
    "MSRV_SOURCE_MISSING"

fresh msrv-source-empty
printf '[package]\nname = "paladin-ai"\nversion = "1.2.3"\n\n[workspace.package]\nrust-version = ""\n' \
    >"${FX}/Cargo.toml"
assert_fire "${FX}" "an empty workspace.package.rust-version gives MSRV_SOURCE_MISSING" \
    "MSRV_SOURCE_MISSING"

fresh msrv-phrases-unmatched
printf '# paladin-ai\n\n```toml\npaladin-ai = "1.2.3"\n```\n\nCurrent version: **1.2.3**.\n' >"${FX}/README.md"
printf '# Guide\n\n```toml\npaladin-llm = { version = "1.2.3" }\n```\n' >"${FX}/docs/src/guide.md"
assert_fire "${FX}" "no MSRV phrase anywhere gives CLASS_UNMATCHED for the phrase class" \
    "CLASS_UNMATCHED" "class 5"

# --- MSRV manifest, CI msrv job and toolchain-floor classes (GATE-09) ---------

fresh msrv-manifest-literal
plant crates/paladin-llm/Cargo.toml 'rust-version = "1.87"'
assert_fire "${FX}" "class 6: a member manifest rust-version = \"1.87\" literal" \
    "MSRV_MISMATCH: crates/paladin-llm/Cargo.toml:${PLANT_LINE}: manifest rust-version states 1.87, workspace rust-version is 1.88"

fresh msrv-ci-pin
replace_in .github/workflows/ci.yml 'uses: dtolnay/rust-toolchain@1.88' 'uses: dtolnay/rust-toolchain@1.80'
assert_fire "${FX}" "class 7: the msrv job's dtolnay/rust-toolchain pin at 1.80" \
    "MSRV_MISMATCH: .github/workflows/ci.yml:$(grep -nF 'rust-toolchain@1.80' "${FX}/.github/workflows/ci.yml" | tail -n1 | cut -d: -f1): msrv job toolchain pin states 1.80, workspace rust-version is 1.88"

fresh msrv-ci-name
replace_in .github/workflows/ci.yml 'name: MSRV (Rust 1.88)' 'name: MSRV (Rust 1.87)'
assert_fire "${FX}" "class 7: the msrv job name MSRV (Rust 1.87)" \
    "MSRV_MISMATCH: .github/workflows/ci.yml:$(line_of .github/workflows/ci.yml 'MSRV (Rust 1.87)'): msrv job name states 1.87, workspace rust-version is 1.88"

fresh msrv-ci-env
replace_in .github/workflows/ci.yml 'RUSTUP_TOOLCHAIN: "1.88"' 'RUSTUP_TOOLCHAIN: "1.86"'
assert_fire "${FX}" "class 7: the msrv job RUSTUP_TOOLCHAIN at 1.86" \
    "MSRV_MISMATCH: .github/workflows/ci.yml:$(line_of .github/workflows/ci.yml 'RUSTUP_TOOLCHAIN'): msrv job RUSTUP_TOOLCHAIN states 1.86, workspace rust-version is 1.88"

fresh msrv-ci-step-name
replace_in .github/workflows/ci.yml 'name: Install Rust 1.88 toolchain' 'name: Install Rust 1.85 toolchain'
assert_fire "${FX}" "class 7: a msrv job step name naming Rust 1.85" \
    "MSRV_MISMATCH: .github/workflows/ci.yml:$(line_of .github/workflows/ci.yml 'Install Rust 1.85'): msrv job step name states 1.85, workspace rust-version is 1.88"

fresh msrv-ci-cache-key
replace_in .github/workflows/ci.yml 'key: msrv-1.88' 'key: msrv-1.84'
assert_fire "${FX}" "class 7: the msrv job cache key msrv-1.84" \
    "MSRV_MISMATCH: .github/workflows/ci.yml:$(line_of .github/workflows/ci.yml 'msrv-1.84'): msrv job cache key states 1.84, workspace rust-version is 1.88"

fresh msrv-dockerfile-floor
replace_in Dockerfile 'FROM rust:1.93-slim-bookworm' 'FROM rust:1.80-slim'
assert_fire "${FX}" "class 8: a Dockerfile FROM rust:1.80-slim below the MSRV" \
    "MSRV_BELOW_FLOOR: Dockerfile:1: 1.80 is below rust-version 1.88"

fresh msrv-devcontainer-floor
replace_in .devcontainer/Dockerfile.dev 'rust:1.97.1-slim-bookworm' 'rust:1.70.0-slim-bookworm'
assert_fire "${FX}" "class 8: a .devcontainer Dockerfile image below the MSRV" \
    "MSRV_BELOW_FLOOR: .devcontainer/Dockerfile.dev:1: 1.70 is below rust-version 1.88"

fresh msrv-toolchain-file-floor
replace_in rust-toolchain.toml 'channel = "1.97.1"' 'channel = "1.80.0"'
assert_fire "${FX}" "class 8: rust-toolchain.toml channel below the MSRV" \
    "MSRV_BELOW_FLOOR: rust-toolchain.toml:2: 1.80 is below rust-version 1.88"

# The Phase 63 scenario: the MSRV is raised and the images were left behind.
fresh msrv-raised-images-left-behind
set_msrv 1.94
assert_fire "${FX}" "raising the MSRV to 1.94 with the 1.93 image left behind fails the floor" \
    "MSRV_BELOW_FLOOR: Dockerfile:1: 1.93 is below rust-version 1.94"

# Never vacuous: a class with no site is a named failure.
fresh msrv-floor-unmatched
rm "${FX}/Dockerfile" "${FX}/.devcontainer/Dockerfile.dev" "${FX}/rust-toolchain.toml"
assert_fire "${FX}" "no Dockerfile and no toolchain file gives CLASS_UNMATCHED for the floor class" \
    "CLASS_UNMATCHED" "class 8"

fresh msrv-ci-unmatched
rm "${FX}/.github/workflows/ci.yml"
assert_fire "${FX}" "no ci.yml msrv job gives CLASS_UNMATCHED for the CI class" \
    "CLASS_UNMATCHED" "class 7"

fresh msrv-ci-no-msrv-job
printf '%s\n' 'name: CI' 'jobs:' '  test:' '    runs-on: ubuntu-latest' '    steps:' \
    '      - uses: dtolnay/rust-toolchain@1.88' >"${FX}/.github/workflows/ci.yml"
assert_fire "${FX}" "a ci.yml without a msrv job gives CLASS_UNMATCHED for the CI class" \
    "CLASS_UNMATCHED" "class 7"

fresh msrv-manifest-unmatched
printf '[package]\nname = "paladin-ai-core"\nversion.workspace = true\n' >"${FX}/crates/paladin-core/Cargo.toml"
assert_fire "${FX}" "no member manifest carrying rust-version gives CLASS_UNMATCHED for the manifest class" \
    "CLASS_UNMATCHED" "class 6"

# Ordering and determinism: three stale strings in two files, all reported,
# sorted by path then line.
fresh ordering
plant docs/src/guide.md 'paladin-ai = "1.2.0"'
GUIDE_LINE_1="${PLANT_LINE}"
plant docs/src/guide.md 'paladin-llm = "1.2.1"'
GUIDE_LINE_2="${PLANT_LINE}"
plant README.md 'paladin-ai = "1.2.2"'
README_LINE="${PLANT_LINE}"
ASSERTIONS=$((ASSERTIONS + 1))
run_guard "${FX}"
first_output="${LAST_OUTPUT}"
n_readme="$(grep -nF "README.md:${README_LINE}: found '1.2.2'" <<<"${LAST_OUTPUT}" | head -n1 | cut -d: -f1)"
n_guide_1="$(grep -nF "docs/src/guide.md:${GUIDE_LINE_1}: found '1.2.0'" <<<"${LAST_OUTPUT}" | head -n1 | cut -d: -f1)"
n_guide_2="$(grep -nF "docs/src/guide.md:${GUIDE_LINE_2}: found '1.2.1'" <<<"${LAST_OUTPUT}" | head -n1 | cut -d: -f1)"
# Byte order: README.md sorts before docs/src/guide.md ('R' < 'd'), and guide lines ascend.
if [ "${LAST_STATUS}" -ne 0 ] && [ -n "${n_readme}" ] && [ -n "${n_guide_1}" ] && [ -n "${n_guide_2}" ] \
    && [ "${n_readme}" -lt "${n_guide_1}" ] && [ "${n_guide_1}" -lt "${n_guide_2}" ]; then
    echo "PASS (fire): all three findings are printed, sorted by path then line"
else
    echo "FAIL: expected all three findings sorted by path then line (status ${LAST_STATUS}, lines '${n_readme}' '${n_guide_1}' '${n_guide_2}')"
    echo "${LAST_OUTPUT}" | sed 's/^/  | /'
    FAILED=$((FAILED + 1))
fi

ASSERTIONS=$((ASSERTIONS + 1))
BEFORE_FX_SUMS="$(tree_sums "${FX}")"
run_guard "${FX}"
if cmp -s <(printf '%s' "${first_output}") <(printf '%s' "${LAST_OUTPUT}"); then
    echo "PASS (fire): two runs over the same tree print byte-identical output"
else
    echo "FAIL: two runs over the same tree printed different output"
    FAILED=$((FAILED + 1))
fi

ASSERTIONS=$((ASSERTIONS + 1))
if [ "$(tree_sums "${FX}")" = "${BEFORE_FX_SUMS}" ] && [ "${LAST_STATUS}" -ne 0 ]; then
    echo "PASS (no mutation): the fixture tree is byte-identical after a failing run"
else
    echo "FAIL: the fixture tree changed across a failing run (or the run did not fail)"
    FAILED=$((FAILED + 1))
fi

# --- Class 9: Cargo feature names in snippets (Phase 70, DOCS-10, D-07) -----
# The fixture's paladin-llm declares `openai`; paladin-ai declares `full` and
# `llm-anthropic`.

fresh feature-unknown
plant docs/src/guide.md 'paladin-llm = { version = "1.2.3", features = ["nope"] }'
assert_fire "${FX}" "class 9: a one-line snippet naming a missing feature" \
    "UNKNOWN_FEATURE: docs/src/guide.md:${PLANT_LINE}: paladin-llm has no feature 'nope'"

fresh feature-multiline
plant docs/src/guide.md 'paladin-llm = { version = "1.2.3", features = ['
plant docs/src/guide.md '    "openai",'
plant docs/src/guide.md '    # "commented-out",'
plant docs/src/guide.md '    "nope",   # a trailing comment'
NOPE_LINE="${PLANT_LINE}"
plant docs/src/guide.md '] }'
assert_fire "${FX}" "class 9: a multi-line array names the line that holds the bad entry" \
    "UNKNOWN_FEATURE: docs/src/guide.md:${NOPE_LINE}: paladin-llm has no feature 'nope'"
assert_absent "class 9: a commented-out array entry is not read" "commented-out"

fresh feature-rename
plant docs/src/guide.md 'x = { package = "paladin-llm", version = "1.2.3", features = ["nope"] }'
assert_fire "${FX}" "class 9: a snippet behind a package = rename" \
    "UNKNOWN_FEATURE: docs/src/guide.md:${PLANT_LINE}: paladin-llm has no feature 'nope'"

fresh feature-rustdoc
plant docs/src/guide.md '//! paladin-llm = { version = "1.2.3", features = ['
plant docs/src/guide.md '//!     "nope",'
NOPE_LINE="${PLANT_LINE}"
plant docs/src/guide.md '//! ] }'
assert_fire "${FX}" "class 9: a snippet in //! lines" \
    "UNKNOWN_FEATURE: docs/src/guide.md:${NOPE_LINE}: paladin-llm has no feature 'nope'"

fresh feature-commented-table
plant docs/src/guide.md '# paladin-llm = { version = "1.2.3", features = ['
plant docs/src/guide.md '#     "nope",'
NOPE_LINE="${PLANT_LINE}"
plant docs/src/guide.md '# ] }'
assert_fire "${FX}" "class 9: a commented-out multi-line snippet is still copy-paste material" \
    "UNKNOWN_FEATURE: docs/src/guide.md:${NOPE_LINE}: paladin-llm has no feature 'nope'"

fresh feature-dependency-table
plant docs/src/guide.md '[dependencies.paladin-llm]'
plant docs/src/guide.md 'features = ["nope"]'
assert_fire "${FX}" "class 9: a [dependencies.<name>] table" \
    "UNKNOWN_FEATURE: docs/src/guide.md:${PLANT_LINE}: paladin-llm has no feature 'nope'"

fresh feature-exempt-guide
plant docs/src/api-reference/migration-guide.md 'paladin-ai = { version = "0.4", features = ["nope"] }'
assert_fire "${FX}" "class 9: the exempt migration guide is not exempt from feature names" \
    "UNKNOWN_FEATURE: docs/src/api-reference/migration-guide.md:${PLANT_LINE}: paladin-ai has no feature 'nope'"
assert_absent "class 9: the migration guide stays exempt from the version classes" "found '0.4'"

fresh feature-case
plant docs/src/guide.md 'paladin-llm = { version = "1.2.3", features = ["Openai"] }'
assert_fire "${FX}" "class 9: feature names are case-sensitive" \
    "UNKNOWN_FEATURE: docs/src/guide.md:${PLANT_LINE}: paladin-llm has no feature 'Openai'"

fresh feature-lookalike
# U+043E (Cyrillic small o) in place of the ASCII o.
plant docs/src/guide.md $'paladin-llm = { version = "1.2.3", features = ["\xd0\xbepenai"] }'
assert_fire "${FX}" "class 9: a non-ASCII look-alike letter is reported, never normalised" \
    "UNKNOWN_FEATURE: docs/src/guide.md:${PLANT_LINE}: paladin-llm has no feature"

fresh feature-none-anywhere
printf '# Guide\n\n- Rust 1.88 or later\n\n```toml\npaladin-llm = { version = "1.2.3" }\n```\n' >"${FX}/docs/src/guide.md"
assert_fire "${FX}" "no feature entry anywhere gives CLASS_UNMATCHED for class 9" \
    "CLASS_UNMATCHED: class 9 (Cargo feature names)"

fresh features-unreadable
rm "${FX}/src/lib.rs"
assert_fire "${FX}" "a root manifest cargo cannot read gives FEATURES_UNREADABLE with cargo's message" \
    "FEATURES_UNREADABLE" "no targets specified"

fresh features-no-packages
printf '%s\n' '[workspace]' 'members = []' '' '[workspace.package]' 'version = "1.2.3"' \
    'rust-version = "1.88"' >"${FX}/Cargo.toml"
assert_fire "${FX}" "an empty package list gives FEATURES_UNREADABLE" \
    "FEATURES_UNREADABLE" "no packages"

# --- Class 10: feature-flag table rows (Phase 70, DOCS-10) -------------------

# plant_table FILE HEADING HEADER_CELL FIRST_CELL -> appends a one-row table under
# HEADING and sets $PLANT_LINE to the line of that row.
plant_table() {
    plant "$1" ''
    plant "$1" "$2"
    plant "$1" ''
    plant "$1" "| $3 | Enables |"
    plant "$1" '|------|---------|'
    plant "$1" "| $4 | x |"
}

fresh table-unknown
plant_table docs/src/guide.md '## Flags' 'Feature flag' '`nope`'
assert_fire "${FX}" "class 10: a 'Feature flag' table row naming no feature" \
    "UNKNOWN_FEATURE: docs/src/guide.md:${PLANT_LINE}: no workspace crate has a feature 'nope'"

fresh table-crate-heading
plant_table crates/paladin-llm/README.md '## The `paladin-llm` flags' 'Flag' '`full` *(default)*'
assert_fire "${FX}" "class 10: a heading naming a crate narrows a 'Flag' table to that crate" \
    "UNKNOWN_FEATURE: crates/paladin-llm/README.md:${PLANT_LINE}: paladin-llm has no feature 'full'"

fresh table-exempt-guide
plant_table docs/src/api-reference/migration-guide.md '## Flags' 'Flag' '`nope`'
assert_fire "${FX}" "class 10: the exempt migration guide is not exempt from feature names" \
    "UNKNOWN_FEATURE: docs/src/api-reference/migration-guide.md:${PLANT_LINE}: " "feature 'nope'"

fresh table-none-anywhere
replace_in docs/src/guide.md '| Flag | Enables |' '| Name | Enables |'
assert_fire "${FX}" "no feature-flag table anywhere gives CLASS_UNMATCHED for class 10" \
    "CLASS_UNMATCHED: class 10 (Feature-flag table rows)"

# --- Passing cases ----------------------------------------------------------

fresh current
assert_silent "${FX}" "a current fixture tree (exempt file holds a stale 0.4 pin) passes" "OK:"

fresh no-finding
plant docs/src/guide.md 'paladin-custom-llm = "0.1"'
plant docs/src/guide.md 'tokio = { version = "1" }'
plant docs/src/guide.md 'paladin-ai = { path = "../x" }'
plant docs/src/guide.md 'package = "paladin-ai-core"'
assert_silent "${FX}" "non-workspace keys, version-less tables and prose produce no finding" "OK:"

fresh label-forms
plant k8s/server/deployment.yaml '    version: "v1.2.3"'
plant k8s/server/deployment.yaml '    version: 1.2.3'
plant k8s/server/deployment.yaml '    version: v1.2.3 # trailing comment'
plant k8s/server/deployment.yaml 'apiVersion: v1'
assert_silent "${FX}" "label forms v1.2.3, \"v1.2.3\" and 1.2.3 pass; apiVersion is never a label" "OK:"

fresh other-images
plant k8s/server/deployment.yaml '          image: paladin:test'
plant k8s/server/deployment.yaml '          image: paladin-server:latest'
plant k8s/server/deployment.yaml '          image: redis:7-alpine'
plant k8s/server/deployment.yaml '          image: rustfs/rustfs:1.0.0'
plant k8s/server/deployment.yaml '          image: example/my-paladin:1.0.0'
assert_silent "${FX}" "non-candidate images (test, latest, redis, rustfs, my-paladin) are not matched" "OK:"

fresh version-outside-k8s
plant docs/src/guide.md 'version: 9.9.9'
assert_silent "${FX}" "a version: line in markdown outside k8s/ is not a class 3 label" "OK:"

fresh not-utf8
printf '\377\376\000paladin-ai = "0.0.1"\377\n' >"${FX}/docs/src/binary.dat"
assert_silent "${FX}" "a file that is not valid UTF-8 under docs/src is skipped, never a crash" "OK:"

# MSRV phrase traps: none of these is an MSRV claim, or each agrees.
fresh msrv-phrase-traps
plant docs/src/guide.md '  ✓ Rust Toolchain: rustc 1.88.0 (6b00bc388 2025-06-23)'
plant docs/src/guide.md 'rustc 1.80.0 (051478957 2024-07-21)'
plant docs/src/guide.md 'Rust 1.95 compiler improvements'
plant docs/src/guide.md 'Requires VS Code 1.85+ for the dev container.'
plant docs/src/guide.md 'async-trait = "0.1.88"'
plant docs/src/guide.md 'serde_json = "^0.1.88"'
assert_silent "${FX}" "rustc transcripts, other Rust versions, VS Code and 0.1.88 are not MSRV claims" "OK:"

fresh msrv-phrase-forms
plant docs/src/guide.md 'Install Rust 1.88+ with rustup.'
plant docs/src/guide.md '> **Why Rust >= 1.88?** Paladin uses edition 2024.'
plant docs/src/guide.md '| Language | Rust (edition 2024, MSRV 1.88) |'
plant docs/src/guide.md '| `msrv` | MSRV (Rust 1.88) | cargo check |'
plant docs/src/guide.md 'We require Rust 1.88 or later.'
plant docs/src/guide.md '- **Current MSRV**: Rust 1.88 (stable)'
assert_silent "${FX}" "every anchored MSRV phrase form at the workspace value passes" "OK:"

# Traps and agreeing sites that must stay green.
fresh msrv-manifest-traps
plant crates/paladin-llm/Cargo.toml 'async-trait = "0.1.88"'
plant crates/paladin-llm/Cargo.toml 'serde = { version = "1.88" }'
plant docs/src/guide.md '  ✓ Rust Toolchain: rustc 1.88.0 (6b00bc388 2025-06-23)'
assert_silent "${FX}" "a 0.1.88 dependency pin and a rustc 1.88.0 transcript are not MSRV claims" "OK:"

fresh msrv-manifest-inherit
plant crates/paladin-llm/Cargo.toml 'rust-version = { workspace = true }'
assert_silent "${FX}" "an inline-table workspace = true rust-version counts as an agreeing site" "OK:"

fresh msrv-manifest-equal-literal
plant crates/paladin-llm/Cargo.toml 'rust-version = "1.88.0"'
assert_silent "${FX}" "a member literal 1.88.0 agrees with rust-version 1.88 on major.minor" "OK:"

fresh msrv-ci-other-jobs
assert_silent "${FX}" "other ci.yml jobs on stable and 1.80 toolchains are ignored" "OK:"

fresh msrv-numeric-floor
set_msrv 1.94
replace_in Dockerfile 'FROM rust:1.93-slim-bookworm' 'FROM rust:1.100-slim'
assert_silent "${FX}" "rust:1.100-slim is above MSRV 1.94 (numeric, not lexical, compare)" "OK:"

fresh msrv-floor-equal
replace_in Dockerfile 'FROM rust:1.93-slim-bookworm' 'FROM rust:1.88-slim-bookworm'
assert_silent "${FX}" "an image exactly at the MSRV satisfies the floor" "OK:"

fresh msrv-floor-unversioned
plant Dockerfile 'FROM rust:slim-bookworm AS other'
plant Dockerfile 'FROM rust:1-slim AS another'
printf '[toolchain]\nchannel = "stable"\n' >"${FX}/rust-toolchain.toml"
assert_silent "${FX}" "unversioned rust:slim, rust:1-slim and channel stable are not floor sites" "OK:"

# Documented limits (PD-07-3): two shapes are deliberately not matched.
fresh limit-table-header
plant docs/src/guide.md '[dependencies.paladin-ai]'
plant docs/src/guide.md 'version = "0.5"'
assert_silent "${FX}" "a [dependencies.<name>] table with version = on the next line is not matched" "OK:"

fresh limit-late-version
plant docs/src/guide.md 'paladin-ai = { features = ['
plant docs/src/guide.md '    "llm-anthropic",'
plant docs/src/guide.md '], version = "0.5" }'
assert_silent "${FX}" "an inline table whose version = follows a multi-line array is not matched" "OK:"

fresh feature-silent
plant docs/src/guide.md 'tokio = { version = "1", features = ["full"] }'
plant docs/src/guide.md 'paladin-ai = { version = "1.2.3", features = [] }'
plant docs/src/guide.md 'paladin-llm = { version = "1.2.3", features = ['
plant docs/src/guide.md '    # "nope",'
plant docs/src/guide.md '] }'
plant docs/src/guide.md 'paladin-llm = { version = "1.2.3", default-features = false }'
assert_silent "${FX}" "class 9: a non-workspace crate and empty arrays add no finding and no count" \
    "class 9 Cargo feature names: 1;"

fresh table-silent
plant_table docs/src/guide.md '## Any crate' 'Flag' '`full` / `openai`'
plant_table docs/src/guide.md '## `paladin-llm`' 'Feature flag' '`openai`'
plant_table docs/src/guide.md '## Command line' 'Flag' '`--nope`'
plant_table docs/src/guide.md '## Words' 'Flag' 'nope'
plant_table docs/src/guide.md '## Not a feature table' 'Variable' '`nope`'
plant docs/src/guide.md ''
plant docs/src/guide.md '```markdown'
plant_table docs/src/guide.md '## Inside a fence' 'Flag' '`nope`'
plant docs/src/guide.md '```'
assert_silent "${FX}" "class 10: command-line flags, plain cells, other tables and fenced tables are silent" \
    "class 10 Feature-flag table rows: 4;"

# --- The real tree ----------------------------------------------------------

ASSERTIONS=$((ASSERTIONS + 1))
LAST_OUTPUT="$("${GUARD}" 2>&1)"
LAST_STATUS=$?
if [ "${LAST_STATUS}" -ne 0 ]; then
    echo "FAIL: expected zero exit for the real tree (got ${LAST_STATUS})"
    echo "${LAST_OUTPUT}" | sed 's/^/  | /'
    FAILED=$((FAILED + 1))
elif ! grep -qF 'OK:' <<<"${LAST_OUTPUT}"; then
    echo "FAIL: the real-tree output carries no OK: line"
    echo "${LAST_OUTPUT}" | sed 's/^/  | /'
    FAILED=$((FAILED + 1))
elif grep -qE 'class [0-9]+[^;)]*: 0[;)]' <<<"${LAST_OUTPUT}"; then
    echo "FAIL: the real-tree OK line reports a zero count for one of its classes"
    echo "${LAST_OUTPUT}" | sed 's/^/  | /'
    FAILED=$((FAILED + 1))
else
    echo "PASS (silent): the real tree passes"
fi

# --- The real scanned files must never be mutated by this test. -------------
ASSERTIONS=$((ASSERTIONS + 1))
AFTER_SUMS="$(real_sums)"
if [ -n "${BEFORE_SUMS}" ] && [ "${BEFORE_SUMS}" = "${AFTER_SUMS}" ]; then
    echo "PASS (no mutation): the real scanned files are byte-identical before and after"
else
    echo "FAIL: a real scanned file was mutated by this test run (or none were found)"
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

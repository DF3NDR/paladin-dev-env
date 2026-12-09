#!/usr/bin/env bash
# check-migration-allowlist_test.sh
#
# Committed regression harness for scripts/check-migration-allowlist.sh
# (PRIM-05). Mirrors the house pattern used by
# tests/scripts/check-codeql-dismissals_test.sh and
# tests/scripts/check-workflow-suppressions_test.sh: every fixture is built
# under a single `mktemp -d` scratch directory removed on exit via a trap,
# the guard is pointed at fixtures via MIGRATION_FILE/ALLOWLIST_FILE (the
# guard's only permitted departure from the CI step it mirrors), and a
# closing assertion compares a BEFORE/AFTER snapshot of the real register
# files to prove this harness wrote nothing (a plain "is the tree clean"
# check would fail whenever the register is mid-edit and uncommitted).
#
# Failing cases are asserted FIRST, matching the "prove it fails" house
# convention, before either passing case is treated as evidence the guard
# works at all. The final case runs the guard against the real,
# unmodified tree -- the live PRIM-05 evidence that both pair lists are empty
# (the §12.2 register and the allowlist hold zero rows and zero entries until
# a v0.12.0 phase records a deliberate break) and that no crate-wide
# cargo-semver-checks allow survives in a Cargo.toml. MIGRATION.md is four
# parts, newest first: §12 (v0.11.1 -> v0.12.0) is the open part and the only
# register the guard reads; §11, §10 and §9 are frozen records, so cases
# 12a-12f pin that the window reads §12.2 up to its §12.3 terminator and
# nothing else.
#
# Usage:  ./tests/scripts/check-migration-allowlist_test.sh
#         Or via `make test-shell-guards`.
# Exit:   0 if every assertion passes; non-zero otherwise, with a report of
#         which assertion(s) failed.

set -uo pipefail

WORKSPACE_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
GUARD="${WORKSPACE_ROOT}/scripts/check-migration-allowlist.sh"

if [ ! -f "${GUARD}" ]; then
    echo "ERROR: guard script not found at ${GUARD}" >&2
    exit 1
fi

SCRATCH="$(mktemp -d "${TMPDIR:-/tmp}/check-migration-allowlist-test.XXXXXX")"
cleanup() {
    rm -rf "${SCRATCH}"
}
trap cleanup EXIT

FAILED=0
ASSERTIONS=0

# The exact 12.2 table header row the guard requires inside the window
# (REGISTER_TABLE_MISSING when it is absent). Every fixture register writes it.
REGISTER_HEADER='| Crate | Type / Trait | Change | Mitigation | Deliberate-breaking? | Req |'

# snapshot_real_tree -> prints a fingerprint of the two real register files:
# their `git status --porcelain` line(s) plus a checksum of each. Taken BEFORE
# any case runs and again at the end; the two must be identical, which proves
# this harness wrote nothing even while the register is mid-edit and
# uncommitted (a bare "git status is empty" check cannot tell).
snapshot_real_tree() {
    (
        cd "${WORKSPACE_ROOT}" || exit 1
        git status --porcelain -- MIGRATION.md .cargo/semver-checks-allowlist.toml
        cksum MIGRATION.md .cargo/semver-checks-allowlist.toml
    )
}
SNAPSHOT_BEFORE="$(snapshot_real_tree)"

# write_migration FILE BODY -> wraps BODY between a §12.2 header and a §12.3
# header, matching the section-scoping the guard's awk relies on: §12.2 is the
# open v0.12.0 register, the only one the guard reads, and the `## 12.3 `
# heading is the terminator of its window.
write_migration() {
    local file="$1" body="$2"
    {
        echo "## 12.2 Rust API changes (compile-affecting; the X-10 register)"
        echo ""
        echo "${REGISTER_HEADER}"
        echo "| --- | --- | --- | --- | --- | --- |"
        printf '%s\n' "${body}"
        echo ""
        echo "## 12.3 Toolchain & dependencies"
    } > "${file}"
}

# write_migration_three_parts FILE BODY11 BODY10 BODY9 [omit-12.3] -> the
# three-part layout MIGRATION.md has since Phase 52 (D-03): a §12.1 / §12.2 /
# §12.3 trio above a frozen §11.1 / §11.2 / §11.3 trio above a frozen §10.2 /
# §10.3 pair. BODY11 goes under §12.2, BODY10 under §11.2 and BODY9 under §10.2,
# each below the table header. A fourth argument of `omit-12.3` leaves out the
# `## 12.3 ` heading, so the §12.2 window has no terminator (case 12d).
write_migration_three_parts() {
    local file="$1" body11="$2" body10="$3" body9="$4" omit="${5:-}"
    {
        echo "## 12.1 Behavioral changes (user-visible without code changes)"
        echo ""
        echo "## 12.2 Rust API changes (compile-affecting; the X-10 register)"
        echo ""
        echo "${REGISTER_HEADER}"
        echo "| --- | --- | --- | --- | --- | --- |"
        printf '%s\n' "${body11}"
        echo ""
        if [ "${omit}" != "omit-12.3" ]; then
            echo "## 12.3 Toolchain & dependencies"
            echo ""
        fi
        echo "## 11.1 Behavioral changes (user-visible without code changes)"
        echo ""
        echo "## 11.2 Rust API changes (compile-affecting; the X-10 register)"
        echo ""
        echo "${REGISTER_HEADER}"
        echo "| --- | --- | --- | --- | --- | --- |"
        printf '%s\n' "${body10}"
        echo ""
        echo "## 11.3 Toolchain & dependencies"
        echo ""
        echo "## 10.2 Rust API changes (compile-affecting; the X-10 register)"
        echo ""
        echo "${REGISTER_HEADER}"
        echo "| --- | --- | --- | --- | --- | --- |"
        printf '%s\n' "${body9}"
        echo ""
        echo "## 10.3 Toolchain & dependencies"
    } > "${file}"
}

# migration_row CRATE TYPE MARKER -> a single well-formed register data row.
# MARKER is the raw contents of the "Deliberate breaking?" cell.
migration_row() {
    local crate="$1" type="$2" marker="$3"
    printf '| `%s` | `%s` (struct) | some change | see allowlist | %s | PRIM-05 |\n' "${crate}" "${type}" "${marker}"
}

# write_allowlist FILE ENTRIES -> writes a minimal allowlist.toml fixture.
write_allowlist() {
    local file="$1" entries="$2"
    printf '%s\n' "${entries}" > "${file}"
}

# allowlist_entry CRATE TYPE -> a single well-formed [[entry]] block.
allowlist_entry() {
    local crate="$1" type="$2"
    cat <<TOML
[[entry]]
crate = "${crate}"
lint = "struct_missing"
migration_row = "${crate} | ${type}"
requirement_id = "PRIM-05"
justification = "fixture justification"
TOML
}

# NO_MANIFESTS is an empty directory used as MANIFEST_ROOT by every fixture
# case that is not about the crate-wide-allow mirror check, so the real
# workspace's Cargo.toml lint tables are never compared against a fixture
# allowlist.
NO_MANIFESTS="${SCRATCH}/no-manifests"
mkdir -p "${NO_MANIFESTS}"

# run_guard MIGRATION ALLOWLIST [MANIFEST_ROOT] -> sets $LAST_OUTPUT and
# $LAST_STATUS
run_guard() {
    local migration="$1" allowlist="$2" manifests="${3:-${NO_MANIFESTS}}"
    LAST_OUTPUT="$(MIGRATION_FILE="${migration}" ALLOWLIST_FILE="${allowlist}" MANIFEST_ROOT="${manifests}" "${GUARD}" 2>&1)"
    LAST_STATUS=$?
}

# write_manifest ROOT CRATE LINT... -> writes ROOT/crates/CRATE/Cargo.toml
# with a cargo-semver-checks lints table allowing each LINT.
write_manifest() {
    local root="$1" crate="$2"
    shift 2
    mkdir -p "${root}/crates/${crate}"
    {
        echo "[package]"
        echo "name = \"${crate}\""
        echo "version = \"0.0.0\""
        echo ""
        echo "[package.metadata.cargo-semver-checks.lints]"
        local lint
        for lint in "$@"; do
            echo "${lint} = \"allow\""
        done
    } > "${root}/crates/${crate}/Cargo.toml"
}

assert_fire() {
    local migration="$1" allowlist="$2" desc="$3" manifests="${4:-${NO_MANIFESTS}}"
    ASSERTIONS=$((ASSERTIONS + 1))
    run_guard "${migration}" "${allowlist}" "${manifests}"
    if [ "${LAST_STATUS}" -eq 0 ]; then
        echo "FAIL: expected non-zero exit for: ${desc} (got 0)"
        echo "${LAST_OUTPUT}" | sed 's/^/  | /'
        FAILED=$((FAILED + 1))
        return
    fi
    echo "PASS (fire): ${desc}"
}

assert_silent() {
    local migration="$1" allowlist="$2" desc="$3" manifests="${4:-${NO_MANIFESTS}}"
    ASSERTIONS=$((ASSERTIONS + 1))
    run_guard "${migration}" "${allowlist}" "${manifests}"
    if [ "${LAST_STATUS}" -ne 0 ]; then
        echo "FAIL: expected zero exit (silent) for: ${desc} (got ${LAST_STATUS})"
        echo "${LAST_OUTPUT}" | sed 's/^/  | /'
        FAILED=$((FAILED + 1))
        return
    fi
    echo "PASS (silent): ${desc}"
}

# assert_token TOKEN DESC -> the last guard run's output must contain TOKEN.
assert_token() {
    local token="$1" desc="$2"
    ASSERTIONS=$((ASSERTIONS + 1))
    if ! grep -qF "${token}" <<<"${LAST_OUTPUT}"; then
        echo "FAIL: expected ${token} in guard output for: ${desc}, got:"
        echo "${LAST_OUTPUT}" | sed 's/^/  | /'
        FAILED=$((FAILED + 1))
        return
    fi
    echo "PASS (named): ${desc}"
}

# --- 1. Register row marked Y with no allowlist entry -> non-zero. --------
f_mig="${SCRATCH}/case1-migration.md"
f_allow="${SCRATCH}/case1-allowlist.toml"
write_migration "${f_mig}" "$(migration_row paladin-fixture Widget Y)"
write_allowlist "${f_allow}" ""
assert_fire "${f_mig}" "${f_allow}" "a Y-marked register row with no allowlist entry"

# --- 2. Allowlist entry with no Y row -> non-zero. -------------------------
f_mig="${SCRATCH}/case2-migration.md"
f_allow="${SCRATCH}/case2-allowlist.toml"
write_migration "${f_mig}" ""
write_allowlist "${f_allow}" "$(allowlist_entry paladin-fixture Widget)"
assert_fire "${f_mig}" "${f_allow}" "an allowlist entry with no matching Y row"

# --- 3. Missing MIGRATION.md -> named non-zero. ----------------------------
ASSERTIONS=$((ASSERTIONS + 1))
LAST_OUTPUT="$(MIGRATION_FILE="${SCRATCH}/does-not-exist.md" ALLOWLIST_FILE="${WORKSPACE_ROOT}/.cargo/semver-checks-allowlist.toml" MANIFEST_ROOT="${NO_MANIFESTS}" "${GUARD}" 2>&1)"
LAST_STATUS=$?
if [ "${LAST_STATUS}" -eq 0 ]; then
    echo "FAIL: expected non-zero exit for missing MIGRATION.md (got 0)"
    FAILED=$((FAILED + 1))
elif ! grep -qF "MIGRATION.md not found" <<<"${LAST_OUTPUT}"; then
    echo "FAIL: expected a named MIGRATION.md-not-found message, got:"
    echo "${LAST_OUTPUT}" | sed 's/^/  | /'
    FAILED=$((FAILED + 1))
else
    echo "PASS (fire): missing MIGRATION.md is a named non-zero failure"
fi

# --- 4. Missing allowlist -> named non-zero. -------------------------------
ASSERTIONS=$((ASSERTIONS + 1))
LAST_OUTPUT="$(MIGRATION_FILE="${WORKSPACE_ROOT}/MIGRATION.md" ALLOWLIST_FILE="${SCRATCH}/does-not-exist.toml" MANIFEST_ROOT="${NO_MANIFESTS}" "${GUARD}" 2>&1)"
LAST_STATUS=$?
if [ "${LAST_STATUS}" -eq 0 ]; then
    echo "FAIL: expected non-zero exit for missing allowlist (got 0)"
    FAILED=$((FAILED + 1))
elif ! grep -qF "allowlist not found" <<<"${LAST_OUTPUT}"; then
    echo "FAIL: expected a named allowlist-not-found message, got:"
    echo "${LAST_OUTPUT}" | sed 's/^/  | /'
    FAILED=$((FAILED + 1))
else
    echo "PASS (fire): missing allowlist is a named non-zero failure"
fi

# --- 5. A Mitigation cell containing a literal `|` inside backticks still
#         resolves (the shifted-column case the CI comment describes). ------
f_mig="${SCRATCH}/case5-migration.md"
f_allow="${SCRATCH}/case5-allowlist.toml"
row="$(printf '| `%s` | `%s` (struct) | some change | see \`a \\| b\` suppression | %s | PRIM-05 |\n' paladin-fixture Widget Y)"
write_migration "${f_mig}" "${row}"
write_allowlist "${f_allow}" "$(allowlist_entry paladin-fixture Widget)"
assert_silent "${f_mig}" "${f_allow}" "a Mitigation cell containing a literal pipe inside backticks still resolves"

# --- 6. Two Y rows for the same crate|type collapse to one set member,
#         matching a single allowlist entry (the paladin-ai | Settings
#         case). -------------------------------------------------------------
f_mig="${SCRATCH}/case6-migration.md"
f_allow="${SCRATCH}/case6-allowlist.toml"
rows="$(migration_row paladin-fixture Widget Y)
$(migration_row paladin-fixture Widget "Y — second occurrence")"
write_migration "${f_mig}" "${rows}"
write_allowlist "${f_allow}" "$(allowlist_entry paladin-fixture Widget)"
assert_silent "${f_mig}" "${f_allow}" "two Y rows for the same crate|type collapse to one set member"

# --- 7. Both empty -> exit 0. -----------------------------------------------
f_mig="${SCRATCH}/case7-migration.md"
f_allow="${SCRATCH}/case7-allowlist.toml"
write_migration "${f_mig}" ""
write_allowlist "${f_allow}" ""
assert_silent "${f_mig}" "${f_allow}" "both register and allowlist empty"

# --- 8. A crate-wide allowed lint with no allowlist entry for that crate
#         -> non-zero, naming the unmirrored crate | lint. The register and
#         allowlist agree (one Widget pair), so only the manifest check can
#         fire. The allowlist entry's lint is struct_missing; the manifest
#         also allows enum_missing, which nothing mirrors. -------------------
f_mig="${SCRATCH}/case8-migration.md"
f_allow="${SCRATCH}/case8-allowlist.toml"
f_root="${SCRATCH}/case8-root"
write_migration "${f_mig}" "$(migration_row paladin-fixture Widget Y)"
write_allowlist "${f_allow}" "$(allowlist_entry paladin-fixture Widget)"
write_manifest "${f_root}" paladin-fixture struct_missing enum_missing
assert_fire "${f_mig}" "${f_allow}" "a crate-wide allowed lint with no allowlist entry" "${f_root}"
if ! grep -qF "paladin-fixture | enum_missing" <<<"${LAST_OUTPUT}"; then
    echo "FAIL: expected the unmirrored 'paladin-fixture | enum_missing' to be named, got:"
    echo "${LAST_OUTPUT}" | sed 's/^/  | /'
    FAILED=$((FAILED + 1))
fi

# --- 9. A lint mirrored only under a DIFFERENT crate does not count. -------
f_mig="${SCRATCH}/case9-migration.md"
f_allow="${SCRATCH}/case9-allowlist.toml"
f_root="${SCRATCH}/case9-root"
write_migration "${f_mig}" "$(migration_row paladin-other Widget Y)"
write_allowlist "${f_allow}" "$(allowlist_entry paladin-other Widget)"
write_manifest "${f_root}" paladin-fixture struct_missing
assert_fire "${f_mig}" "${f_allow}" "a lint mirrored only under a different crate" "${f_root}"

# --- 10. Every crate-wide allowed lint mirrored for its own crate -> 0. ----
f_mig="${SCRATCH}/case10-migration.md"
f_allow="${SCRATCH}/case10-allowlist.toml"
f_root="${SCRATCH}/case10-root"
write_migration "${f_mig}" "$(migration_row paladin-fixture Widget Y)"
write_allowlist "${f_allow}" "$(allowlist_entry paladin-fixture Widget)"
write_manifest "${f_root}" paladin-fixture struct_missing
assert_silent "${f_mig}" "${f_allow}" "every crate-wide allowed lint is mirrored for its own crate" "${f_root}"

# --- 10a. A Y row under §12.2 with its allowlist entry -> 0 (the §12.2
#          register is read). ---------------------------------------------------
f_mig="${SCRATCH}/case10a-migration.md"
f_allow="${SCRATCH}/case10a-allowlist.toml"
write_migration_three_parts "${f_mig}" "$(migration_row paladin-fixture Widget Y)" "" ""
write_allowlist "${f_allow}" "$(allowlist_entry paladin-fixture Widget)"
assert_silent "${f_mig}" "${f_allow}" "a Y row under §12.2 with its allowlist entry (12.2 register is read)"

# --- 10b. A Y row under §12.2 with NO allowlist entry -> non-zero (an
#          unregistered deliberate break cannot hide under §12.2). -------------
f_mig="${SCRATCH}/case10b-migration.md"
f_allow="${SCRATCH}/case10b-allowlist.toml"
write_migration_three_parts "${f_mig}" "$(migration_row paladin-fixture Widget Y)" "" ""
write_allowlist "${f_allow}" ""
assert_fire "${f_mig}" "${f_allow}" "a Y row under §12.2 with no allowlist entry"

# --- 12a. Y rows ONLY under the frozen §11.2 and §10.2, empty allowlist -> 0
#          (the frozen registers record breaks already shipped against older
#          baselines, which 0.11.0 now contains; they are no longer read). -----
f_mig="${SCRATCH}/case12a-migration.md"
f_allow="${SCRATCH}/case12a-allowlist.toml"
write_migration_three_parts "${f_mig}" "" "$(migration_row paladin-fixture Widget Y)" "$(migration_row paladin-other Gadget Y)"
write_allowlist "${f_allow}" ""
assert_silent "${f_mig}" "${f_allow}" "Y rows only under the frozen §11.2 and §10.2 with an empty allowlist (frozen registers are not read)"

# --- 12b. A Y row under §12.2 plus Y rows under the frozen §11.2/§10.2, only
#          the §12.2 entry -> 0. ------------------------------------------------
f_mig="${SCRATCH}/case12b-migration.md"
f_allow="${SCRATCH}/case12b-allowlist.toml"
write_migration_three_parts "${f_mig}" "$(migration_row paladin-fixture Widget Y)" "$(migration_row paladin-fixture Old10 Y)" "$(migration_row paladin-other Old9 Y)"
write_allowlist "${f_allow}" "$(allowlist_entry paladin-fixture Widget)"
assert_silent "${f_mig}" "${f_allow}" "a §12.2 Y row with its entry passes beside Y rows under the frozen §11.2 and §10.2"

# --- 12c. A Y row placed under §12.1 (outside the register window), no
#          allowlist entry -> 0 (not read). -------------------------------------
f_mig="${SCRATCH}/case12c-migration.md"
f_allow="${SCRATCH}/case12c-allowlist.toml"
{
    echo "## 12.1 Behavioral changes (user-visible without code changes)"
    echo ""
    echo "${REGISTER_HEADER}"
    echo "| --- | --- | --- | --- | --- | --- |"
    migration_row paladin-fixture Widget Y
    echo ""
    echo "## 12.2 Rust API changes (compile-affecting; the X-10 register)"
    echo ""
    echo "${REGISTER_HEADER}"
    echo "| --- | --- | --- | --- | --- | --- |"
    echo ""
    echo "## 12.3 Toolchain & dependencies"
} > "${f_mig}"
write_allowlist "${f_allow}" ""
assert_silent "${f_mig}" "${f_allow}" "a Y row under §12.1 is outside the register window and is not read"

# --- 12d. Pitfall 3: a §12.2 table with NO `## 12.3 ` heading, followed by a
#          frozen §11.2 Y row and an empty allowlist -> non-zero. Before the
#          heading contract the window ran on into the frozen registers and read
#          that row as open; now the missing terminator is the named
#          HEADING_MISSING and the frozen row is never read. ---------------------
f_mig="${SCRATCH}/case12d-migration.md"
f_allow="${SCRATCH}/case12d-allowlist.toml"
write_migration_three_parts "${f_mig}" "" "$(migration_row paladin-fixture Widget Y)" "" omit-12.3
write_allowlist "${f_allow}" ""
assert_fire "${f_mig}" "${f_allow}" "a §12.2 window with no §12.3 terminator is a named failure, not a run-on into the frozen §11.2 register"
assert_token "HEADING_MISSING" "the missing-terminator failure names HEADING_MISSING"
if grep -qF "paladin-fixture | Widget" <<<"${LAST_OUTPUT}"; then
    echo "FAIL: the frozen §11.2 pair 'paladin-fixture | Widget' was read despite the missing terminator:"
    echo "${LAST_OUTPUT}" | sed 's/^/  | /'
    FAILED=$((FAILED + 1))
fi

# --- 12e. Two §12.2 rows, allowlist entries listed in the REVERSE order -> 0
#          (set equality is order-independent). -----------------------------------
f_mig="${SCRATCH}/case12e-migration.md"
f_allow="${SCRATCH}/case12e-allowlist.toml"
rows="$(migration_row paladin-fixture Alpha Y)
$(migration_row paladin-fixture Omega Y)"
write_migration_three_parts "${f_mig}" "${rows}" "" ""
write_allowlist "${f_allow}" "$(allowlist_entry paladin-fixture Omega)
$(allowlist_entry paladin-fixture Alpha)"
assert_silent "${f_mig}" "${f_allow}" "allowlist entries in the reverse order of their §12.2 rows are still set-equal"

# --- 12f. The REAL MIGRATION.md carries `## 12.3 ` after `## 12.2 ` (the
#          window's terminator exists), both before the frozen `# 11.` part.
#          The number of deliberate-breaking (Y) data rows between them is
#          reported but not pinned: the register fills as a release line
#          records its deliberate breaks, and case 11 below holds the real
#          register set-equal to the real allowlist. A manual N row (for
#          example a `#[doc(hidden)]` item invisible to cargo-semver-checks)
#          is a legal data row and is not read by the gate. ---------------------
ASSERTIONS=$((ASSERTIONS + 1))
real_mig="${WORKSPACE_ROOT}/MIGRATION.md"
l112="$(grep -n '^## 12\.2 ' "${real_mig}" | head -n1 | cut -d: -f1)"
l113="$(grep -n '^## 12\.3 ' "${real_mig}" | head -n1 | cut -d: -f1)"
l10="$(grep -n '^# 11\. ' "${real_mig}" | head -n1 | cut -d: -f1)"
if [ -z "${l112}" ] || [ -z "${l113}" ] || [ -z "${l10}" ]; then
    echo "FAIL: real MIGRATION.md is missing '## 12.2 ' (${l112:-none}), '## 12.3 ' (${l113:-none}) or '# 11. ' (${l10:-none})"
    FAILED=$((FAILED + 1))
elif ! { [ "${l112}" -lt "${l113}" ] && [ "${l113}" -lt "${l10}" ]; }; then
    echo "FAIL: real MIGRATION.md order is wrong: '## 12.2 ' at ${l112}, '## 12.3 ' at ${l113}, '# 11. ' at ${l10}"
    FAILED=$((FAILED + 1))
else
    # Same marker rule as scripts/check-migration-allowlist.sh: a deliberate
    # break is any field from 6 on that is exactly Y or starts with Y then a
    # space, em dash or hyphen.
    window_rows="$(sed -n "$((l112 + 1)),$((l113 - 1))p" "${real_mig}" | { grep '^| `' || true; } | awk -F'|' '{
        for (k = 6; k <= NF; k++) {
            v = $k; gsub(/^[ \t]+|[ \t]+$/, "", v);
            if (v == "Y" || v ~ /^Y[ \t—-]/) { n++; break }
        }
    } END { print n + 0 }')"
    echo "PASS (shape): real MIGRATION.md has '## 12.3 ' (line ${l113}) after '## 12.2 ' (line ${l112}), before '# 11.' (line ${l10}), with ${window_rows} deliberate-breaking row(s) between"
fi

# --- 13a. GATE-02: a register whose `## 12.2 ` heading was renamed to
#          `## 12.2b ` (a Y row beneath it, empty allowlist) must FAIL with the
#          named HEADING_MISSING, never compare two empty sets and pass. ---------
f_mig="${SCRATCH}/case13a-migration.md"
f_allow="${SCRATCH}/case13a-allowlist.toml"
write_migration "${f_mig}" "$(migration_row paladin-fixture Widget Y)"
sed -i 's/^## 12\.2 /## 12.2b /' "${f_mig}"
write_allowlist "${f_allow}" ""
assert_fire "${f_mig}" "${f_allow}" "a renamed ## 12.2 heading is a named failure, not a silent empty-set pass"
assert_token "HEADING_MISSING" "the renamed-heading failure names HEADING_MISSING"

# --- 13b. GATE-02: the `## 12.2 ` opener missing entirely (the section was
#          deleted, not renamed) -> named HEADING_MISSING. -----------------------
f_mig="${SCRATCH}/case13b-migration.md"
f_allow="${SCRATCH}/case13b-allowlist.toml"
write_migration "${f_mig}" "$(migration_row paladin-fixture Widget Y)"
sed -i '/^## 12\.2 /d' "${f_mig}"
write_allowlist "${f_allow}" ""
assert_fire "${f_mig}" "${f_allow}" "a register with no ## 12.2 opener at all"
assert_token "HEADING_MISSING" "the missing-opener failure names HEADING_MISSING"

# --- 13c. The opener duplicated (a second `## 12.2 ` after the first) ->
#          named HEADING_DUPLICATE; the guard will not guess which is real. -------
f_mig="${SCRATCH}/case13c-migration.md"
f_allow="${SCRATCH}/case13c-allowlist.toml"
write_migration "${f_mig}" ""
{
    echo ""
    echo "## 12.2 Rust API changes (a stray second copy)"
    echo ""
    echo "${REGISTER_HEADER}"
} >> "${f_mig}"
write_allowlist "${f_allow}" ""
assert_fire "${f_mig}" "${f_allow}" "a duplicated ## 12.2 opener"
assert_token "HEADING_DUPLICATE" "the duplicated-opener failure names HEADING_DUPLICATE"

# --- 13d. The `## 12.3 ` terminator missing (the opener is intact) -> named
#          HEADING_MISSING (the window would otherwise have no end). -------------
f_mig="${SCRATCH}/case13d-migration.md"
f_allow="${SCRATCH}/case13d-allowlist.toml"
write_migration "${f_mig}" ""
sed -i '/^## 12\.3 /d' "${f_mig}"
write_allowlist "${f_allow}" ""
assert_fire "${f_mig}" "${f_allow}" "a register with no ## 12.3 terminator"
assert_token "HEADING_MISSING" "the missing-terminator failure names HEADING_MISSING"

# --- 13e. The terminator placed BEFORE the opener -> named HEADING_ORDER. -------
f_mig="${SCRATCH}/case13e-migration.md"
f_allow="${SCRATCH}/case13e-allowlist.toml"
{
    echo "## 12.3 Toolchain & dependencies"
    echo ""
    echo "## 12.2 Rust API changes (compile-affecting; the X-10 register)"
    echo ""
    echo "${REGISTER_HEADER}"
    echo "| --- | --- | --- | --- | --- | --- |"
    migration_row paladin-fixture Widget Y
} > "${f_mig}"
write_allowlist "${f_allow}" ""
assert_fire "${f_mig}" "${f_allow}" "a ## 12.3 terminator placed before the ## 12.2 opener"
assert_token "HEADING_ORDER" "the misordered-heading failure names HEADING_ORDER"

# --- 13f. The opener present ONLY inside a triple-backtick fence (a quoted
#          example, not a heading) -> named HEADING_MISSING. ---------------------
f_mig="${SCRATCH}/case13f-migration.md"
f_allow="${SCRATCH}/case13f-allowlist.toml"
{
    echo '```markdown'
    echo "## 12.2 Rust API changes (compile-affecting; the X-10 register)"
    echo ""
    echo "${REGISTER_HEADER}"
    echo "| --- | --- | --- | --- | --- | --- |"
    migration_row paladin-fixture Widget Y
    echo '```'
    echo ""
    echo "## 12.3 Toolchain & dependencies"
} > "${f_mig}"
write_allowlist "${f_allow}" ""
assert_fire "${f_mig}" "${f_allow}" "a ## 12.2 opener that exists only inside a code fence"
assert_token "HEADING_MISSING" "the fence-only-opener failure names HEADING_MISSING"

# --- 13g. The 12.2 table header row deleted from an otherwise valid register
#          -> named REGISTER_TABLE_MISSING. ---------------------------------------
f_mig="${SCRATCH}/case13g-migration.md"
f_allow="${SCRATCH}/case13g-allowlist.toml"
write_migration "${f_mig}" "$(migration_row paladin-fixture Widget Y)"
grep -vxF "${REGISTER_HEADER}" "${f_mig}" > "${f_mig}.tmp" && mv "${f_mig}.tmp" "${f_mig}"
write_allowlist "${f_allow}" ""
assert_fire "${f_mig}" "${f_allow}" "a ## 12.2 register whose table header row was deleted"
assert_token "REGISTER_TABLE_MISSING" "the missing-header failure names REGISTER_TABLE_MISSING"

# --- 13h. GATE-01 idempotency: the guard run twice on the same fixture gives
#          the same exit status and the same output (it leaves no state that a
#          second run could read; the closing snapshot proves no tracked file
#          changed). ----------------------------------------------------------------
f_mig="${SCRATCH}/case13h-migration.md"
f_allow="${SCRATCH}/case13h-allowlist.toml"
write_migration "${f_mig}" "$(migration_row paladin-fixture Widget Y)"
write_allowlist "${f_allow}" "$(allowlist_entry paladin-fixture Widget)"
ASSERTIONS=$((ASSERTIONS + 1))
run_guard "${f_mig}" "${f_allow}"
first_status="${LAST_STATUS}"
first_output="${LAST_OUTPUT}"
run_guard "${f_mig}" "${f_allow}"
if [ "${first_status}" -eq 0 ] && [ "${first_status}" -eq "${LAST_STATUS}" ] && [ "${first_output}" = "${LAST_OUTPUT}" ]; then
    echo "PASS (idempotent): two runs on the same tree give the same exit status and the same output"
else
    echo "FAIL: two runs differ or the first was not clean (statuses ${first_status} / ${LAST_STATUS}):"
    echo "${first_output}" | sed 's/^/  1| /'
    echo "${LAST_OUTPUT}" | sed 's/^/  2| /'
    FAILED=$((FAILED + 1))
fi

# --- 14. GATE-04: the crate-wide-allow mirror reads manifests structurally
#         (tomllib), so every spelling of a lint override is seen. Each red case
#         uses an EMPTY register and an EMPTY allowlist, so only the manifest
#         mirror can fire; the unmirrored `paladin-fixture | enum_missing` pair
#         must be named. -------------------------------------------------------

# write_manifest_raw ROOT CRATE BODY -> ROOT/crates/CRATE/Cargo.toml with a
# [package] header followed by BODY verbatim (the spelling under test).
write_manifest_raw() {
    local root="$1" crate="$2" body="$3"
    mkdir -p "${root}/crates/${crate}"
    {
        echo "[package]"
        echo "name = \"${crate}\""
        echo "version = \"0.0.0\""
        echo ""
        printf '%s\n' "${body}"
    } > "${root}/crates/${crate}/Cargo.toml"
}

# mirror_case LABEL DESC BODY -> red case: BODY is a manifest spelling of the
# lint `enum_missing` that nothing mirrors.
mirror_case() {
    local label="$1" desc="$2" body="$3"
    local m="${SCRATCH}/case14${label}-migration.md" a="${SCRATCH}/case14${label}-allowlist.toml" r="${SCRATCH}/case14${label}-root"
    write_migration "${m}" ""
    write_allowlist "${a}" ""
    write_manifest_raw "${r}" paladin-fixture "${body}"
    assert_fire "${m}" "${a}" "${desc}" "${r}"
    assert_token "paladin-fixture | enum_missing" "${desc}: the unmirrored crate | lint is named"
}

mirror_case a "a crate-wide lint set to \"warn\" is not mirrored" '[package.metadata.cargo-semver-checks.lints]
enum_missing = "warn"'
mirror_case b "a crate-wide lint spelled with a single-quoted literal 'allow' is not mirrored" "[package.metadata.cargo-semver-checks.lints]
enum_missing = 'allow'"
mirror_case c "a crate-wide lint spelled as a dotted key is not mirrored" '[package.metadata.cargo-semver-checks]
lints.enum_missing = "allow"'
mirror_case d "a crate-wide lint spelled in an inline table is not mirrored" '[package.metadata.cargo-semver-checks]
lints = { enum_missing = "allow" }'
mirror_case e "a crate-wide lint set through a { level = ... } table is not mirrored" '[package.metadata.cargo-semver-checks.lints]
enum_missing = { level = "warn" }'

# --- 14f. A workspace-level cargo-semver-checks lints table -> the named
#          WORKSPACE_LINT_OVERRIDE (not expanded per member: the allowlist
#          forbids wildcards). ----------------------------------------------------
f_mig="${SCRATCH}/case14f-migration.md"
f_allow="${SCRATCH}/case14f-allowlist.toml"
f_root="${SCRATCH}/case14f-root"
write_migration "${f_mig}" ""
write_allowlist "${f_allow}" ""
mkdir -p "${f_root}"
cat > "${f_root}/Cargo.toml" <<'TOML'
[workspace]
members = ["crates/*"]

[workspace.metadata.cargo-semver-checks.lints]
enum_missing = "allow"
TOML
assert_fire "${f_mig}" "${f_allow}" "a workspace-level cargo-semver-checks lints table" "${f_root}"
assert_token "WORKSPACE_LINT_OVERRIDE" "the workspace lints table failure names WORKSPACE_LINT_OVERRIDE"

# --- 14g. A manifest tomllib cannot parse -> the named MANIFEST_PARSE_ERROR,
#          never a skip. ----------------------------------------------------------
f_mig="${SCRATCH}/case14g-migration.md"
f_allow="${SCRATCH}/case14g-allowlist.toml"
f_root="${SCRATCH}/case14g-root"
write_migration "${f_mig}" ""
write_allowlist "${f_allow}" ""
mkdir -p "${f_root}/crates/paladin-broken"
printf '[package\nname = "paladin-broken"\nthis is = = not toml\n' > "${f_root}/crates/paladin-broken/Cargo.toml"
assert_fire "${f_mig}" "${f_allow}" "an unparseable crate manifest" "${f_root}"
assert_token "MANIFEST_PARSE_ERROR" "the unparseable manifest failure names MANIFEST_PARSE_ERROR"

# --- 14h. The same dotted-key override, mirrored by an allowlist entry for its
#          own crate -> 0 (the structural read still honours the mirror). ---------
f_mig="${SCRATCH}/case14h-migration.md"
f_allow="${SCRATCH}/case14h-allowlist.toml"
f_root="${SCRATCH}/case14h-root"
write_migration "${f_mig}" "$(migration_row paladin-fixture Widget Y)"
write_allowlist "${f_allow}" "$(allowlist_entry paladin-fixture Widget)"
write_manifest_raw "${f_root}" paladin-fixture '[package.metadata.cargo-semver-checks]
lints.struct_missing = "allow"'
assert_silent "${f_mig}" "${f_allow}" "a dotted-key crate-wide lint mirrored for its own crate" "${f_root}"

# --- 11. The REAL tree -> exit 0, and the pair list the guard prints for the
#         §12.2 register is identical to the one it prints for the allowlist.
#         The count is not pinned: both sides are empty when a release line
#         opens and grow together as it records deliberate breaks. ------------
ASSERTIONS=$((ASSERTIONS + 1))
LAST_OUTPUT="$("${GUARD}" 2>&1)"
LAST_STATUS=$?
if [ "${LAST_STATUS}" -ne 0 ]; then
    echo "FAIL: expected zero exit for the real tree (got ${LAST_STATUS})"
    echo "${LAST_OUTPUT}" | sed 's/^/  | /'
    FAILED=$((FAILED + 1))
else
    register_pairs="$(awk '/deliberate-breaking crate\|type pairs:$/ { side = 1; next }
        /^Allowlist crate\|type pairs:$/ { side = 2; next }
        / \| / { if (side == 1) print }' <<<"${LAST_OUTPUT}")"
    allowlist_pairs="$(awk '/deliberate-breaking crate\|type pairs:$/ { side = 1; next }
        /^Allowlist crate\|type pairs:$/ { side = 2; next }
        / \| / { if (side == 2) print }' <<<"${LAST_OUTPUT}")"
    if [ "${register_pairs}" != "${allowlist_pairs}" ]; then
        echo "FAIL: the real tree exited zero but its register and allowlist pair lists differ:"
        echo "${LAST_OUTPUT}" | sed 's/^/  | /'
        FAILED=$((FAILED + 1))
    else
        pair_count="$(grep -c ' | ' <<<"${register_pairs}" || true)"
        echo "PASS (silent): the real tree is set-equal with ${pair_count} pair(s) on both sides"
    fi
fi

# --- The real tree must never be mutated by this test: the AFTER snapshot of
#     the two register files must equal the BEFORE snapshot taken at the top. --
ASSERTIONS=$((ASSERTIONS + 1))
SNAPSHOT_AFTER="$(snapshot_real_tree)"
if [ "${SNAPSHOT_BEFORE}" = "${SNAPSHOT_AFTER}" ]; then
    echo "PASS (no mutation): the BEFORE and AFTER snapshots of MIGRATION.md and the allowlist are identical"
else
    echo "FAIL: MIGRATION.md or the allowlist changed while this test ran:"
    echo "  before:"
    echo "${SNAPSHOT_BEFORE}" | sed 's/^/  | /'
    echo "  after:"
    echo "${SNAPSHOT_AFTER}" | sed 's/^/  | /'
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

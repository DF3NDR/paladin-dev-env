#!/usr/bin/env bash
# check-migration-allowlist.sh
#
# Single implementation of the semver-allowlist set-equality gate (PRIM-05;
# Phase 52 D-06 / CIREL-03). CI runs this file as the step "Check semver
# allowlist is set-equal to the MIGRATION.md register" of the required
# `License & Dependency Policy` job in .github/workflows/ci.yml (the inline
# awk copy that used to live in the `semver` job was deleted), and the same
# script backs `make check-migration-allowlist` and `make check-gates`, so a
# local run and CI produce exactly the same pair sets. It is offline: awk,
# grep, comm, sort and diff, plus python3's tomllib for the manifest mirror.
#
# ROW-LEVEL (D-04): the comparison is the SET of `crate | type` PAIRS, not
# just crate names -- a §12.2 row and an allowlist entry naming DIFFERENT
# types under the SAME crate must fail. The set is a DEDUPLICATED set, never
# a row count against an entry count: two `Y` rows under §12.2 that name the
# same crate and type legitimately mirror the SAME allowlist entry -- they
# must collapse to one set member.
#
# Inputs are resolved relative to the workspace root (derived from this
# script's own location, never the caller's cwd), and may be overridden via
# MIGRATION_FILE / ALLOWLIST_FILE -- fixture seams for this guard's own
# regression harness, so it can point the script at fixtures without ever
# touching the real tree. A missing input file is a named non-zero failure,
# never a silently-empty comparison. Both pair lists are written to a
# `mktemp -d` scratch directory (never a fixed /tmp path, so concurrent runs
# cannot collide) and are printed before the diff.
#
# CRATE-WIDE ALLOW MIRROR (CI runs it as part of this same step): after the
# pair comparison, every lint id a crate allows crate-wide in its
# `[package.metadata.cargo-semver-checks.lints]` table (any value, any TOML
# spelling -- read with tomllib) must appear in at least one allowlist
# `[[entry]]` for that same crate; a workspace-level lints table is the named
# failure WORKSPACE_LINT_OVERRIDE and an unparseable manifest MANIFEST_PARSE_ERROR.
# Without it the Cargo.toml allows -- which silence the tool for the whole crate,
# not for one item -- are a convention, not a gate. Manifests are read from
# `${MANIFEST_ROOT}/Cargo.toml` and `${MANIFEST_ROOT}/crates/*/Cargo.toml`;
# MANIFEST_ROOT defaults to the workspace root and is overridable for the
# same reason as the two files above (fixture seam).
#
# Usage:  ./scripts/check-migration-allowlist.sh
#         MIGRATION_FILE=/path/to/MIGRATION.md \
#         ALLOWLIST_FILE=/path/to/allowlist.toml \
#         MANIFEST_ROOT=/path/to/workspace \
#           ./scripts/check-migration-allowlist.sh
# Exit:   0 if the two crate|type pair sets are set-equal and every
#         crate-wide allowed lint is mirrored in the allowlist; non-zero
#         otherwise, or if either input file is missing.

set -euo pipefail

WORKSPACE_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
MIGRATION_FILE="${MIGRATION_FILE:-${WORKSPACE_ROOT}/MIGRATION.md}"
ALLOWLIST_FILE="${ALLOWLIST_FILE:-${WORKSPACE_ROOT}/.cargo/semver-checks-allowlist.toml}"
MANIFEST_ROOT="${MANIFEST_ROOT:-${WORKSPACE_ROOT}}"

# The ONE place the open register's section number lives. Edited once per
# milestone, when MIGRATION.md gains the next part above the current one and the
# previous part is frozen (v0.12.0 reads section 12). It is a named constant and
# not derived from the workspace version on purpose: the version stays 0.11.1
# until the release phase, and a derived value would read an absent section. A
# missing or renamed heading is a named failure either way (HEADING_MISSING).
OPEN_REGISTER="12"
OPEN_HEADING="## ${OPEN_REGISTER}.2 "
TERM_HEADING="## ${OPEN_REGISTER}.3 "

if [ ! -f "${MIGRATION_FILE}" ]; then
    echo "ERROR: MIGRATION.md not found at ${MIGRATION_FILE}" >&2
    exit 1
fi
if [ ! -f "${ALLOWLIST_FILE}" ]; then
    echo "ERROR: allowlist not found at ${ALLOWLIST_FILE}" >&2
    exit 1
fi

SCRATCH="$(mktemp -d "${TMPDIR:-/tmp}/check-migration-allowlist.XXXXXX")"
trap 'rm -rf "${SCRATCH}"' EXIT

MIGRATION_PAIRS="${SCRATCH}/migration-deliberate-pairs.txt"
ALLOWLIST_PAIRS="${SCRATCH}/allowlist-pairs.txt"

# Register side: scoped to the §12.2 section only. MIGRATION.md is a
# four-part guide, newest first. §12.2 is the open v0.11.1 -> v0.12.0
# register and the only one this gate reads: a deliberate break landing in
# v0.12.0 must add a §12.2 row and an allowlist entry in the same commit.
# §11.2, §10.2 and §9.2 are frozen records of breaks already shipped against
# older baselines, so they are no longer read; a `Y` there, or anywhere
# else outside the window, can't leak in. The window ends at the `## 12.3 `
# heading, which is its terminator and MUST exist: without it the awk range
# would run on through the frozen parts and read them as if they were open
# (the harness pins this).
#
# HEADING CONTRACT (GATE-02): a gate that reads an absent window compares two
# empty sets and is green for the wrong reason. So before extraction the
# opener and the terminator are each counted OUTSIDE triple-backtick fences
# (a heading that exists only inside a code fence is not a heading) and the run
# fails with a named error when: either is absent (HEADING_MISSING), either
# appears more than once (HEADING_DUPLICATE), or the terminator does not come
# after the opener (HEADING_ORDER); then the window must hold the exact table
# header row once (REGISTER_TABLE_MISSING). Heading matching is a literal prefix test
# (awk index), not a regex, so the constant never needs escaping.
#
# Data rows are selected by a leading pipe
# immediately followed by a backtick, which excludes the table header and
# its `---` separator row. Field 2 is the crate (trimmed of
# spaces/tabs/backticks); field 3's FIRST backtick-quoted identifier is the
# type, so a long parenthetical like "StopReason (defined in ...)" still
# reduces to `StopReason`. The deliberate-breaking marker is located by
# scanning fields 6 through NF (never a fixed column) for a trimmed value
# that is exactly "Y" or begins with "Y" followed by a space, em dash or
# hyphen: one register row's Mitigation cell contains a literal `|` inside a
# backticked span, which under naive `-F'|'` splitting shifts that row's
# marker one field to the right -- scanning the range instead of a fixed
# column is what keeps that row from being silently skipped. All trimming
# happens inside awk (no sed backreferences) so that shellcheck reports
# nothing here. Both greps below tolerate exit 1 (no matches: an empty
# register or an empty allowlist is a legal state -- both empty is the
# set-equal baseline this check shipped with) while still failing on exit 2
# (a real error).
HEADING_COUNTS="$(awk -v open="${OPEN_HEADING}" -v term="${TERM_HEADING}" '
    /^[ \t]*```/ { fence = !fence; next }
    fence { next }
    index($0, open) == 1 { oc++; if (!ol) ol = NR }
    index($0, term) == 1 { tc++; if (!tl) tl = NR }
    END { print oc + 0, tc + 0, ol + 0, tl + 0 }
' "${MIGRATION_FILE}")"
read -r OPEN_COUNT TERM_COUNT OPEN_LINE TERM_LINE <<<"${HEADING_COUNTS}"
if [ "${OPEN_COUNT}" -eq 0 ]; then
    echo "ERROR: HEADING_MISSING: no '${OPEN_HEADING}' register heading outside a code fence in ${MIGRATION_FILE}" >&2
    exit 1
fi
if [ "${TERM_COUNT}" -eq 0 ]; then
    echo "ERROR: HEADING_MISSING: no '${TERM_HEADING}' terminator heading outside a code fence in ${MIGRATION_FILE}" >&2
    exit 1
fi
if [ "${OPEN_COUNT}" -gt 1 ] || [ "${TERM_COUNT}" -gt 1 ]; then
    echo "ERROR: HEADING_DUPLICATE: '${OPEN_HEADING}' appears ${OPEN_COUNT} time(s) and '${TERM_HEADING}' ${TERM_COUNT} time(s) in ${MIGRATION_FILE} (exactly one of each is required)" >&2
    exit 1
fi
if [ "${TERM_LINE}" -le "${OPEN_LINE}" ]; then
    echo "ERROR: HEADING_ORDER: '${TERM_HEADING}' (line ${TERM_LINE}) does not come after '${OPEN_HEADING}' (line ${OPEN_LINE}) in ${MIGRATION_FILE}" >&2
    exit 1
fi

REGISTER_WINDOW="${SCRATCH}/register-window.txt"
awk -v open="${OPEN_HEADING}" -v term="${TERM_HEADING}" '
    /^[ \t]*```/ { fence = !fence; next }
    fence { next }
    index($0, term) == 1 { flag = 0 }
    index($0, open) == 1 { flag = 1; next }
    flag
' "${MIGRATION_FILE}" > "${REGISTER_WINDOW}"

# The window must carry the exact register table header row exactly once
# (GATE-02): a window with the right headings but no table has nothing for the
# data-row filter to read and would compare two empty sets. Trailing blanks and
# a CR are ignored so a CRLF checkout does not read as a missing header.
REGISTER_HEADER='| Crate | Type / Trait | Change | Mitigation | Deliberate-breaking? | Req |'
HEADER_COUNT="$(awk -v hdr="${REGISTER_HEADER}" '
    { line = $0; sub(/[ \t\r]+$/, "", line) }
    line == hdr { n++ }
    END { print n + 0 }
' "${REGISTER_WINDOW}")"
if [ "${HEADER_COUNT}" -ne 1 ]; then
    echo "ERROR: REGISTER_TABLE_MISSING: the '${OPEN_HEADING}' register window holds ${HEADER_COUNT} copies of the table header row '${REGISTER_HEADER}' (exactly one is required) in ${MIGRATION_FILE}" >&2
    exit 1
fi

{ grep -E '^\| `' "${REGISTER_WINDOW}" || test $? -eq 1; } \
    | awk -F'|' '{
        crate=$2; gsub(/^[ \t`]+|[ \t`]+$/, "", crate);
        type=$3; ident="";
        if (match(type, /`[^`]+`/)) ident = substr(type, RSTART+1, RLENGTH-2);
        deliberate="";
        for (k = 6; k <= NF; k++) {
          v = $k; gsub(/^[ \t]+|[ \t]+$/, "", v);
          if (v == "Y" || v ~ /^Y[ \t—-]/) { deliberate = "Y"; break }
        }
        if (deliberate == "Y") print crate " | " ident
      }' \
    | sort -u > "${MIGRATION_PAIRS}"

# Allowlist side: each [[entry]]'s `migration_row = "crate | type"` value is
# split on the pipe (with surrounding whitespace), and the type portion has
# backticks stripped and is reduced to its first whitespace-delimited token
# -- e.g. `require_authentication (fn)` reduces to `require_authentication`,
# matching the register side's reduction of `` `require_authentication`
# (fn) `` to the same identifier. Same shellcheck-cleanliness reasoning as
# the register side: all trimming happens inside awk, never a sed
# backreference.
{ grep -E '^\s*migration_row\s*=' "${ALLOWLIST_FILE}" || test $? -eq 1; } \
    | awk -F'"' '{print $2}' \
    | awk -F' *\\| *' '{
        crate=$1; type=$2; gsub(/`/, "", type); sub(/ .*$/, "", type);
        print crate " | " type
      }' \
    | sort -u > "${ALLOWLIST_PAIRS}"

echo "MIGRATION.md §${OPEN_REGISTER}.2 deliberate-breaking crate|type pairs:"
cat "${MIGRATION_PAIRS}"
echo "Allowlist crate|type pairs:"
cat "${ALLOWLIST_PAIRS}"

STATUS=0
if ! diff -u "${MIGRATION_PAIRS}" "${ALLOWLIST_PAIRS}"; then
    echo "::error::Allowlist and MIGRATION.md §${OPEN_REGISTER}.2 deliberate-breaking crate|type pairs are not set-equal (see diff above)."
    STATUS=1
fi

# Crate-wide allows side (the crate-wide-allow mirror, see the header). The
# allowlist side is every `crate | lint` pair named by an [[entry]]; the
# manifest side is every `crate | lint` pair a Cargo.toml sets in its
# cargo-semver-checks lints table. A manifest lint with no allowlist pair is
# unmirrored. Entries are flushed at the next [[entry]] header (or EOF) so
# the order of `crate` and `lint` inside an entry does not matter, and
# comment lines never match because the key must start the line.
ALLOWLIST_LINTS="${SCRATCH}/allowlist-lints.txt"
MANIFEST_LINTS="${SCRATCH}/manifest-lints.txt"
UNMIRRORED_LINTS="${SCRATCH}/unmirrored-lints.txt"

awk '
    function flush() { if (crate != "" && lint != "") print crate " | " lint; crate = ""; lint = "" }
    /^\[\[entry\]\]/ { flush(); next }
    /^[ \t]*crate[ \t]*=/ { split($0, a, "\""); crate = a[2]; next }
    /^[ \t]*lint[ \t]*=/ { split($0, a, "\""); lint = a[2]; next }
    END { flush() }
' "${ALLOWLIST_FILE}" | sort -u > "${ALLOWLIST_LINTS}"

# Manifest side (GATE-04): tomllib, not awk. A line-oriented read only saw the
# `[package.metadata.cargo-semver-checks.lints]` section spelling with a
# double-quoted "allow"; a `warn`/`deny` value, a single-quoted literal, a dotted
# key, an inline table or a `{ level = ... }` value each silenced or re-levelled
# a lint without being mirrored. tomllib normalises every one of those spellings
# into the same dict, so EVERY key under
# package.metadata."cargo-semver-checks".lints is a crate-wide override whatever
# its value, and is emitted as `crate | lint` for the same comm -23 comparison.
# A workspace-level `workspace.metadata."cargo-semver-checks".lints` table is the
# named failure WORKSPACE_LINT_OVERRIDE (it is not expanded per member: the
# allowlist forbids wildcards, and none exists today). A manifest tomllib cannot
# parse, or whose lints table has an unexpected shape, is MANIFEST_PARSE_ERROR --
# never a skip. The interpreter runs isolated (-I), parses only, and evals nothing.
if ! command -v python3 >/dev/null 2>&1; then
    echo "ERROR: python3 (3.11+, for tomllib) is required to read the crate manifests." >&2
    exit 1
fi
if ! python3 -I - "${MANIFEST_ROOT}" > "${MANIFEST_LINTS}" <<'PY'
import sys
import tomllib
from pathlib import Path

root = Path(sys.argv[1])
manifests = [root / "Cargo.toml"] + sorted(root.glob("crates/*/Cargo.toml"))
KEY = "cargo-semver-checks"
failed = False


def fail(token, message):
    global failed
    failed = True
    print(f"ERROR: {token}: {message}", file=sys.stderr)


lines = set()
for manifest in manifests:
    if not manifest.is_file():
        continue
    try:
        with manifest.open("rb") as handle:
            data = tomllib.load(handle)
    except (tomllib.TOMLDecodeError, UnicodeDecodeError, OSError) as err:
        fail("MANIFEST_PARSE_ERROR", f"{manifest} could not be parsed: {err}")
        continue

    workspace_meta = data.get("workspace", {}).get("metadata", {})
    ws_checks = workspace_meta.get(KEY) if isinstance(workspace_meta, dict) else None
    if isinstance(ws_checks, dict) and "lints" in ws_checks:
        fail(
            "WORKSPACE_LINT_OVERRIDE",
            f"{manifest} sets workspace.metadata.{KEY}.lints; a workspace-wide "
            "lint override cannot be mirrored one crate at a time -- move it to "
            "the member crates' own tables and mirror each in the allowlist",
        )

    package = data.get("package")
    package_meta = package.get("metadata", {}) if isinstance(package, dict) else {}
    checks = package_meta.get(KEY) if isinstance(package_meta, dict) else None
    if not isinstance(checks, dict) or "lints" not in checks:
        continue
    table = checks["lints"]
    if not isinstance(table, dict):
        fail("MANIFEST_PARSE_ERROR", f"{manifest} package.metadata.{KEY}.lints is not a table")
        continue
    name = package.get("name") if isinstance(package, dict) else None
    if not isinstance(name, str) or not name:
        fail("MANIFEST_PARSE_ERROR", f"{manifest} sets crate-wide lints but has no [package] name")
        continue
    for lint in table:
        lines.add(f"{name} | {lint}")

for line in sorted(lines):
    print(line)
sys.exit(1 if failed else 0)
PY
then
    exit 1
fi
sort -u -o "${MANIFEST_LINTS}" "${MANIFEST_LINTS}"

comm -23 "${MANIFEST_LINTS}" "${ALLOWLIST_LINTS}" > "${UNMIRRORED_LINTS}"
if [ -s "${UNMIRRORED_LINTS}" ]; then
    echo "Crate-wide cargo-semver-checks allows with no allowlist entry (crate | lint):"
    cat "${UNMIRRORED_LINTS}"
    echo "::error::Every lint allowed in a crate's [package.metadata.cargo-semver-checks.lints] table must appear in at least one ${ALLOWLIST_FILE##*/} entry for that crate (see list above)."
    STATUS=1
fi

if [ "${STATUS}" -ne 0 ]; then
    exit 1
fi
echo "Allowlist is set-equal to the MIGRATION.md §${OPEN_REGISTER}.2 deliberate-breaking register (crate|type pairs)."
echo "Every crate-wide cargo-semver-checks allow is mirrored by an allowlist entry (crate|lint pairs)."

#!/usr/bin/env bash
# check-doc-models.sh
#
# Offline, read-only gate that keeps deprecated model ids out of the material a
# new user copies (Phase 58, SHIP-10, DF-18). The maintainer's keyed first-run
# walk on the published 0.11.0 crates found the Quickstart's `.model("gpt-4")`
# failing against a real OpenAI key with `model_not_found` (the id is retired),
# and the same id sat at about 110 more copyable sites. A one-off sweep goes
# stale, so this gate turns a returning deprecated id into a red
# `make check-gates` and a red CI job.
#
# Deprecated ids live in the single DEPRECATED_IDS array below, so a later
# deprecation is a one-line change. Only ids measured dead belong there.
#
# Registry-membership rule (Phase 67, MODEL-03, D-16, D-19): every OpenAI-shaped
# token on every scanned line, in any form, must be an id the seeded registry
# knows. The seeded ids are read from the `pub(crate) static OPENAI` block of
# crates/paladin-llm/src/registry/seeded.rs (override with --seeded <file>), so
# there is no second hand-maintained list. An OpenAI-shaped token is `gpt-<digit>...`,
# `chatgpt-...`, `chat-latest`, `o1`/`o3`/`o4` (optionally `-<suffix>`),
# `text-davinci-...`, `dall-e-...`, `gpt-image-...` or `whisper-1`, and the
# character before it is not one of `[A-Za-z0-9._/:-]` (so `openai/x` and
# `mock-gpt-4` are not tokens). Two exclusions: a seeded id followed by
# `-YYYY-MM-DD` (a provider-dated snapshot, mirroring `undated_snapshot` in
# crates/paladin-llm/src/pricing.rs) and `text-embedding-*` ids pass. A token
# the deprecated-id rule already reported on the same line is not reported
# twice. Zero seeded ids parsed (missing file, missing block, empty block) is
# the named failure ZERO_SEEDED, never a silent pass.
#
# Scanned set (each file read as UTF-8; a file that is not valid UTF-8 is
# skipped, never a crash): README.md, every *.md under docs/src, and every file
# under examples/ with the suffix .rs, .md, .yaml, .yml, .toml, .json, .sh or .py.
#
# A deprecated id is reported only in a copyable form:
#   - the exact id between matching " ... ", ' ... ' or ` ... ` delimiters;
#   - a YAML line whose key contains `model` and whose value is exactly the id
#     (optionally followed by a `#` comment);
#   - `--model` followed by a space or `=` and exactly the id.
# The deprecated-id rule alone does not report ids that merely share the prefix
# (gpt-4o, gpt-4o-mini, gpt-4-turbo, gpt-4-32k, gpt-4-invalid, mock-gpt-4) or
# illustrative output lines such as `Models: gpt-4, gpt-3.5-turbo`; those are
# the registry-membership rule's business (seeded ids pass, the rest are
# reported as unseeded).
#
# Allowlist (default scripts/check-doc-models.allowlist): one entry per line,
# `<path>|<line substring>|<reason>`, path relative to the root. A hit of either
# rule is exempt only when it sits in <path> on a line containing the substring. Every
# entry needs a reason (ALLOW_NO_REASON otherwise), a malformed line is
# ALLOW_MALFORMED, and an entry that exempts no hit is STALE_ALLOW: an
# allowlist that outlives its line would hide the next real site.
#
# Output: one `<file>:<line>: deprecated model id '<id>' (<form>)` line per
# deprecated hit and one `<file>:<line>: unseeded OpenAI model id '<id>' (no row
# in registry/seeded.rs)` line per membership hit, then a last line:
#   OK: <N> file(s) scanned, 0 deprecated model literal(s) (allowlisted: <K>); <S> seeded OpenAI id(s) read from <path>
#   FAIL: <M> deprecated model literal(s) in <F> file(s)[; <U> unseeded OpenAI id(s)][; <S> STALE_ALLOW ...]
# Zero files scanned is the named failure ZERO_FILES and zero seeded ids is
# ZERO_SEEDED, never a silent pass.
#
# Usage:  ./scripts/check-doc-models.sh [--root <dir>] [--allowlist <file>] [--seeded <file>]
# Exit:   0 clean, 1 findings or a bad/stale allowlist entry, 2 usage error,
#         zero files scanned or zero seeded ids read.

set -euo pipefail

# The one place a deprecated id is named.
DEPRECATED_IDS=("gpt-4")

WORKSPACE_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
ROOT="${WORKSPACE_ROOT}"
ALLOWLIST="${WORKSPACE_ROOT}/scripts/check-doc-models.allowlist"
SEEDED="${WORKSPACE_ROOT}/crates/paladin-llm/src/registry/seeded.rs"

while [ "$#" -gt 0 ]; do
    case "$1" in
        --root)
            [ "$#" -ge 2 ] || { echo "ERROR: --root needs a directory" >&2; exit 2; }
            ROOT="$2"
            shift 2
            ;;
        --allowlist)
            [ "$#" -ge 2 ] || { echo "ERROR: --allowlist needs a file" >&2; exit 2; }
            ALLOWLIST="$2"
            shift 2
            ;;
        --seeded)
            [ "$#" -ge 2 ] || { echo "ERROR: --seeded needs a file" >&2; exit 2; }
            SEEDED="$2"
            shift 2
            ;;
        *)
            echo "ERROR: unknown argument: $1" >&2
            echo "Usage: $0 [--root <dir>] [--allowlist <file>] [--seeded <file>]" >&2
            exit 2
            ;;
    esac
done

# A relative --seeded path resolves against the workspace root.
case "${SEEDED}" in
    /*) ;;
    *) SEEDED="${WORKSPACE_ROOT}/${SEEDED}" ;;
esac

if ! command -v python3 >/dev/null 2>&1; then
    echo "ERROR: python3 is required for the scanner." >&2
    exit 2
fi
if [ ! -d "${ROOT}" ]; then
    echo "ERROR: root is not a directory: ${ROOT}" >&2
    exit 2
fi
if [ ! -r "${ALLOWLIST}" ]; then
    echo "ERROR: allowlist is not readable: ${ALLOWLIST}" >&2
    exit 2
fi

exec python3 - "${ROOT}" "${ALLOWLIST}" "${SEEDED}" "${DEPRECATED_IDS[@]}" <<'PY'
import os
import re
import sys

root, allowlist_path, seeded_path, *deprecated_ids = sys.argv[1:]

EXAMPLE_SUFFIXES = (".rs", ".md", ".yaml", ".yml", ".toml", ".json", ".sh", ".py")
TOKEN_TAIL = r"(?![A-Za-z0-9._-])"


def rel(path):
    return os.path.relpath(path, root).replace(os.sep, "/")


def discover():
    found = []
    readme = os.path.join(root, "README.md")
    if os.path.isfile(readme):
        found.append(readme)
    for top, suffixes in (("docs/src", (".md",)), ("examples", EXAMPLE_SUFFIXES)):
        base = os.path.join(root, top)
        for dirpath, dirnames, filenames in os.walk(base):
            dirnames.sort()
            for name in sorted(filenames):
                if name.endswith(suffixes):
                    found.append(os.path.join(dirpath, name))
    return found


def patterns(model_id):
    esc = re.escape(model_id)
    return [
        ("double-quoted", re.compile('"' + esc + '"')),
        ("single-quoted", re.compile("'" + esc + "'")),
        ("backticked", re.compile("`" + esc + "`")),
        (
            "yaml value",
            re.compile(
                r"^\s*(?:-\s+)?[A-Za-z0-9_.-]*model[A-Za-z0-9_.-]*\s*:\s*"
                + esc
                + r"\s*(?:#.*)?$"
            ),
        ),
        ("--model flag", re.compile(r"--model[ =]" + esc + TOKEN_TAIL)),
    ]


PATTERNS = {model_id: patterns(model_id) for model_id in deprecated_ids}


def load_allowlist():
    entries = []
    problems = []
    with open(allowlist_path, encoding="utf-8") as fh:
        for number, raw in enumerate(fh, start=1):
            line = raw.rstrip("\n")
            if not line.strip() or line.lstrip().startswith("#"):
                continue
            parts = line.split("|", 2)
            if len(parts) != 3 or not parts[0].strip() or not parts[1]:
                problems.append(
                    f"ALLOW_MALFORMED: {allowlist_path}:{number}: "
                    "want '<path>|<line substring>|<reason>'"
                )
                continue
            if not parts[2].strip():
                problems.append(
                    f"ALLOW_NO_REASON: {allowlist_path}:{number}: "
                    f"entry '{parts[0].strip()}|{parts[1]}' carries no reason"
                )
                continue
            entries.append(
                {"path": parts[0].strip(), "needle": parts[1], "line": number, "used": 0}
            )
    return entries, problems


OPENAI_BLOCK_START = "pub(crate) static OPENAI: &[SeededProfile] = &["
OPENAI_BLOCK_END = "    ];"
SEEDED_ROW = re.compile(r'model:\s*"([^"]+)"')

# An OpenAI-shaped token: the head names the family, the tail takes the rest of the
# id characters. The lookbehind keeps `openai/x`, `mock-gpt-4` and `a.gpt-4` out.
OPENAI_TOKEN = re.compile(
    r"(?<![A-Za-z0-9._/:-])"
    r"(?:gpt-[0-9]|chatgpt-|chat-latest|o[134](?![A-Za-z0-9_])"
    r"|text-davinci-|dall-e-|gpt-image-|whisper-1)"
    r"[A-Za-z0-9._-]*"
)
DATED_SUFFIX = re.compile(r"-[0-9]{4}-[0-9]{2}-[0-9]{2}$")


def load_seeded():
    """The model ids of the OPENAI block, or [] when the file or block is absent."""
    try:
        with open(seeded_path, encoding="utf-8") as fh:
            lines = fh.read().splitlines()
    except (OSError, UnicodeDecodeError):
        return []
    ids = []
    inside = False
    for text in lines:
        if not inside:
            inside = OPENAI_BLOCK_START in text
            continue
        if text == OPENAI_BLOCK_END:
            break
        match = SEEDED_ROW.search(text)
        if match:
            ids.append(match.group(1))
    return ids


def passes_membership(token, seeded):
    """Seeded, a dated snapshot of a seeded id, or a text-embedding id."""
    if token in seeded or token.startswith("text-embedding-"):
        return True
    dated = DATED_SUFFIX.search(token)
    return bool(dated) and dated.start() > 0 and token[: dated.start()] in seeded


def unseeded_tokens(text, seeded):
    """Distinct OpenAI-shaped tokens on `text` with no seeded row, in line order."""
    found = []
    for match in OPENAI_TOKEN.finditer(text):
        token = match.group(0).rstrip(".-_")
        if token and token not in found and not passes_membership(token, seeded):
            found.append(token)
    return found


seeded_ids = load_seeded()
if not seeded_ids:
    print(f"ZERO_SEEDED: no OpenAI model id parsed from {seeded_path}")
    print(
        "FAIL: 0 seeded OpenAI id(s) read; a membership check with no members "
        "proves nothing"
    )
    sys.exit(2)
seeded = set(seeded_ids)

files = discover()
entries, problems = load_allowlist()

if not files:
    print(f"ZERO_FILES: no file to scan under {root} (README.md, docs/src, examples)")
    print("FAIL: 0 file(s) scanned (ZERO_FILES); a gate that reads nothing proves nothing")
    sys.exit(2)

hits = []
allowlisted = 0
for path in files:
    try:
        with open(path, encoding="utf-8") as fh:
            lines = fh.read().splitlines()
    except (OSError, UnicodeDecodeError):
        continue
    name = rel(path)
    for number, text in enumerate(lines, start=1):
        found = []
        deprecated_here = set()
        for model_id in deprecated_ids:
            form = next((f for f, rx in PATTERNS[model_id] if rx.search(text)), None)
            if form is not None:
                found.append(("deprecated", model_id, form))
                deprecated_here.add(model_id)
        for token in unseeded_tokens(text, seeded):
            if token not in deprecated_here:
                found.append(("unseeded", token, ""))
        if not found:
            continue
        exempt = [e for e in entries if e["path"] == name and e["needle"] in text]
        if exempt:
            for entry in exempt:
                entry["used"] += 1
            allowlisted += len(found)
            continue
        for kind, token, form in found:
            hits.append((name, number, kind, token, form))

stale = [e for e in entries if e["used"] == 0]
for name, number, kind, token, form in hits:
    if kind == "deprecated":
        print(f"{name}:{number}: deprecated model id '{token}' ({form})")
    else:
        print(
            f"{name}:{number}: unseeded OpenAI model id '{token}' "
            "(no row in registry/seeded.rs)"
        )
for problem in problems:
    print(problem)
for entry in stale:
    print(
        f"STALE_ALLOW: {allowlist_path}:{entry['line']}: entry "
        f"'{entry['path']}|{entry['needle']}' exempts no flagged line"
    )

if hits or problems or stale:
    deprecated_count = sum(1 for h in hits if h[2] == "deprecated")
    unseeded_count = len(hits) - deprecated_count
    extra = ""
    if unseeded_count:
        extra += f"; {unseeded_count} unseeded OpenAI id(s)"
    if stale:
        extra += f"; {len(stale)} STALE_ALLOW entr{'y' if len(stale) == 1 else 'ies'}"
    if problems:
        extra += f"; {len(problems)} bad allowlist line(s)"
    print(
        f"FAIL: {deprecated_count} deprecated model literal(s) in "
        f"{len({h[0] for h in hits})} file(s){extra}"
    )
    sys.exit(1)

print(
    f"OK: {len(files)} file(s) scanned, 0 deprecated model literal(s) "
    f"(allowlisted: {allowlisted}); {len(seeded)} seeded OpenAI id(s) read from "
    f"{seeded_path}"
)
PY

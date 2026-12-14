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
# skipped, never a crash): README.md, every *.md under docs/src, every file
# under examples/ with the suffix .rs, .md, .yaml, .yml, .toml, .json, .sh or .py,
# and the non-test Rust of src/, crates/*/src/ and crates/doc-examples/ (Phase 67,
# D-17). The scope is explicit: the scanner walks these directories itself, so it
# does not depend on the ignore rules of rg or git.
#
# Non-test Rust (D-17): only the text of string literals (delimiters included) and
# of `//`, `///`, `//!` and `/* */` comments is read, so an identifier such as `o1`
# or `gpt_4` is not a model id. Both rules and the allowlist apply as for docs; the
# allowlist substring is matched against the whole source line. Test code is not
# gated, so a negative test may name a bad id on purpose. Skipped as test code:
#   - files named tests.rs, *_tests.rs or *_test.rs, and files under a `tests/`
#     directory;
#   - a file declared by `#[cfg(<predicate naming test>)] mod <name>;` in its parent
#     (resolved to <name>.rs or <name>/mod.rs beside the parent, honouring
#     `#[path = "..."]`), and a file whose first inner attribute is `#![cfg(test)]`;
#   - the braces of `#[cfg(<predicate naming test>)] mod <name> { ... }`, found by
#     matching braces on code with strings and comments blanked. The cut is made
#     only at a test-guarded `mod`, never at the first `#[cfg(test)]`: a
#     `#[cfg(test)]` on a function or `use` leaves the real code after it scanned
#     (Pitfall 9), and `#[cfg(not(test))]` is not a test predicate.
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


def rust_candidates():
    """Every .rs file of the Rust scan scope, in a stable order (no test-code skips yet)."""
    bases = [os.path.join(root, "src")]
    crates = os.path.join(root, "crates")
    if os.path.isdir(crates):
        for name in sorted(os.listdir(crates)):
            if name == "doc-examples":
                bases.append(os.path.join(crates, name))
            else:
                bases.append(os.path.join(crates, name, "src"))
    found = []
    for base in bases:
        for dirpath, dirnames, filenames in os.walk(base):
            dirnames.sort()
            for name in sorted(filenames):
                if name.endswith(".rs"):
                    found.append(os.path.join(dirpath, name))
    return found


def is_test_named(path):
    """tests.rs, *_tests.rs, *_test.rs, or any file under a `tests/` directory."""
    parts = rel(path).split("/")
    name = parts[-1]
    return (
        "tests" in parts[:-1]
        or name == "tests.rs"
        or name.endswith(("_tests.rs", "_test.rs"))
    )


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


# --- Non-test Rust (D-17) ----------------------------------------------------

BLANK_NON_NEWLINE = re.compile(r"[^\n]")
RUST_START = re.compile(r"//|/\*|(?<![A-Za-z0-9_])b?r#*\"|(?<![A-Za-z0-9_])b?\"|(?<![A-Za-z0-9_])b?'")
RUST_STRING = re.compile(r'b?"(?:[^"\\]|\\.)*"', re.DOTALL)
RUST_RAW_HEAD = re.compile(r'b?r(#*)"')
RUST_CHAR = re.compile(r"b?'(?:\\.[^'\n]*|[^\\'\n])'")
RUST_BLOCK_EDGE = re.compile(r"/\*|\*/")
CFG_OUTER = re.compile(r"#\s*\[\s*cfg\s*\(")
CFG_INNER = re.compile(r"#\s*!\s*\[\s*cfg\s*\(")
PATH_ATTR = re.compile(r'#\s*\[\s*path\s*=\s*"([^"]*)"\s*\]')
MOD_ITEM = re.compile(
    r"(?:pub(?:\s*\([^)]*\))?\s+)?(?:unsafe\s+)?mod\s+([A-Za-z_][A-Za-z0-9_]*)\s*([{;])"
)
TEST_WORD = re.compile(r"(?<![A-Za-z0-9_])test(?![A-Za-z0-9_])")
NOT_GROUP = re.compile(r"(?<![A-Za-z0-9_])not\s*\(")


def blank(text):
    """`text` with every character but a newline replaced by a space."""
    return BLANK_NON_NEWLINE.sub(" ", text)


def rust_spans(src):
    """(start, end) of every string literal, char literal and comment in `src`."""
    spans = []
    pos = 0
    while True:
        match = RUST_START.search(src, pos)
        if match is None:
            return spans
        start = match.start()
        token = match.group(0)
        if token == "//":
            end = src.find("\n", start)
            end = len(src) if end < 0 else end
        elif token == "/*":
            depth = 1
            end = match.end()
            while depth:
                edge = RUST_BLOCK_EDGE.search(src, end)
                if edge is None:
                    end = len(src)
                    break
                depth += 1 if edge.group(0) == "/*" else -1
                end = edge.end()
        elif token.endswith("'"):
            literal = RUST_CHAR.match(src, start)
            if literal is None:  # a lifetime such as 'a, not a literal
                pos = match.end()
                continue
            end = literal.end()
        elif "r" in token:
            head = RUST_RAW_HEAD.match(src, start)
            close = src.find('"' + head.group(1), head.end())
            end = len(src) if close < 0 else close + 1 + len(head.group(1))
        else:
            literal = RUST_STRING.match(src, start)
            end = len(src) if literal is None else literal.end()
        spans.append((start, end))
        pos = end


def split_rust(src):
    """(code, text): `src` with strings and comments blanked, and with code blanked."""
    code_parts = []
    text_parts = []
    pos = 0
    for start, end in rust_spans(src):
        gap = src[pos:start]
        code_parts.append(gap)
        text_parts.append(blank(gap))
        code_parts.append(blank(src[start:end]))
        text_parts.append(src[start:end])
        pos = end
    gap = src[pos:]
    code_parts.append(gap)
    text_parts.append(blank(gap))
    return "".join(code_parts), "".join(text_parts)


def balanced_end(code, open_at, opener, closer):
    """Index just past the `closer` matching the `opener` at `open_at`, or -1."""
    depth = 0
    for index in range(open_at, len(code)):
        char = code[index]
        if char == opener:
            depth += 1
        elif char == closer:
            depth -= 1
            if depth == 0:
                return index + 1
    return -1


def names_test(predicate):
    """True when a cfg predicate names `test` outside a `not(...)` group."""
    while True:
        match = NOT_GROUP.search(predicate)
        if match is None:
            break
        end = balanced_end(predicate, match.end() - 1, "(", ")")
        predicate = predicate[: match.start()] + " " + (predicate[end:] if end > 0 else "")
    return bool(TEST_WORD.search(predicate))


def analyse_rust(src):
    """Return (code, text, regions, declared, whole_file_test) for one Rust file.

    regions: (start, end) offsets of every `#[cfg(..test..)] mod name { .. }`.
    declared: (name, path attribute or None) of every top-level
    `#[cfg(..test..)] mod name;`.
    """
    code, text = split_rust(src)
    regions = []
    declared = []
    inner = CFG_INNER.search(code)
    whole_file_test = False
    if inner is not None:
        open_at = inner.end() - 1
        end = balanced_end(code, open_at, "(", ")")
        whole_file_test = end > 0 and names_test(code[open_at + 1 : end - 1])
    pos = 0
    while True:
        attr = CFG_OUTER.search(code, pos)
        if attr is None:
            break
        open_at = attr.end() - 1
        close = balanced_end(code, open_at, "(", ")")
        if close < 0:
            break
        pos = close
        if not names_test(code[open_at + 1 : close - 1]):
            continue
        cursor = close
        bracket = re.compile(r"\s*\]\s*").match(code, cursor)
        if bracket is None:
            continue
        cursor = bracket.end()
        path_value = None
        while code.startswith("#", cursor):  # further outer attributes
            path = PATH_ATTR.match(src, cursor)
            if path is not None:
                path_value = path.group(1)
            bracket_at = code.find("[", cursor)
            end = balanced_end(code, bracket_at, "[", "]") if bracket_at >= 0 else -1
            if end < 0:
                break
            cursor = end
            cursor = re.compile(r"\s*").match(code, cursor).end()
        item = MOD_ITEM.match(code, cursor)
        if item is None:
            continue  # a cfg(test) fn, use or impl: not a cut point
        if item.group(2) == "{":
            end = balanced_end(code, item.end() - 1, "{", "}")
            regions.append((attr.start(), len(code) if end < 0 else end))
            pos = max(pos, regions[-1][1])
        elif code.count("{", 0, attr.start()) == code.count("}", 0, attr.start()):
            declared.append((item.group(1), path_value))
    return code, text, regions, declared, whole_file_test


def declared_files(path, declared):
    """Files that `#[cfg(test)] mod name;` lines in `path` point at."""
    directory = os.path.dirname(path)
    stem = os.path.splitext(os.path.basename(path))[0]
    base = directory if stem in ("lib", "main", "mod") else os.path.join(directory, stem)
    found = []
    for name, path_value in declared:
        if path_value is not None:
            found.append(os.path.normpath(os.path.join(directory, path_value)))
        else:
            found.append(os.path.normpath(os.path.join(base, name + ".rs")))
            found.append(os.path.normpath(os.path.join(base, name, "mod.rs")))
    return found


def read_text(path):
    try:
        with open(path, encoding="utf-8") as fh:
            return fh.read()
    except (OSError, UnicodeDecodeError):
        return None


def non_test_rust():
    """{path: [(line number, scanned text, raw line)]} for every non-test Rust file."""
    analysed = {}
    skipped = set()
    for path in rust_candidates():
        src = read_text(path)
        if src is None:
            continue
        analysed[path] = (src, *analyse_rust(src))
        skipped.update(declared_files(path, analysed[path][4]))
    result = {}
    for path, (src, _code, text, regions, _declared, whole_file_test) in analysed.items():
        if whole_file_test or is_test_named(path) or os.path.normpath(path) in skipped:
            continue
        for start, end in regions:
            text = text[:start] + blank(text[start:end]) + text[end:]
        result[path] = list(
            zip(range(1, len(src) + 2), text.split("\n"), src.split("\n"))
        )
    return result


seeded_ids = load_seeded()
if not seeded_ids:
    print(f"ZERO_SEEDED: no OpenAI model id parsed from {seeded_path}")
    print(
        "FAIL: 0 seeded OpenAI id(s) read; a membership check with no members "
        "proves nothing"
    )
    sys.exit(2)
seeded = set(seeded_ids)

doc_files = discover()
rust_files = non_test_rust()
files = doc_files + list(rust_files)
entries, problems = load_allowlist()

if not files:
    print(
        f"ZERO_FILES: no file to scan under {root} "
        "(README.md, docs/src, examples, non-test Rust in src and crates)"
    )
    print("FAIL: 0 file(s) scanned (ZERO_FILES); a gate that reads nothing proves nothing")
    sys.exit(2)

hits = []
allowlisted = 0
for path in files:
    if path in rust_files:
        numbered = rust_files[path]
    else:
        source = read_text(path)
        if source is None:
            continue
        numbered = [(n, t, t) for n, t in enumerate(source.splitlines(), start=1)]
    name = rel(path)
    for number, text, raw in numbered:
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
        exempt = [e for e in entries if e["path"] == name and e["needle"] in raw]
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

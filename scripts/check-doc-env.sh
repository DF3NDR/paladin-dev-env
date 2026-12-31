#!/usr/bin/env bash
# check-doc-env.sh
#
# Offline, read-only gate that keeps the documentation from naming an environment
# variable that no product, script or example code reads (Phase 70, DOCS-11,
# decision D-08). An operator who exports such a name gets the old behaviour and
# no warning. This gate compares the names used in the docs with the names the
# code reads.
#
# Docs scanned: README.md and every *.md under docs/src.
#
# A name is an ASCII run of upper-case letters, digits and underscores that
# starts with a letter, compared exactly. A run ending in `_` is a prefix
# mention such as `APP_`, not a name.
#
# Where a docs name is taken from:
#   - `export NAME=...` (every name on the `export` command);
#   - `NAME=value`, at the start of a line or after a space, quote, backtick or
#     `(`; this covers `NAME=value command`, `-e NAME=` and `- NAME=value`;
#   - `-e NAME` and `--env NAME`;
#   - `$NAME` and `${NAME...}`;
#   - `env::var("NAME")`, `env!("NAME")`;
#   - a YAML `- name: NAME` line, and an indented `NAME:` key of two characters
#     or more (`    F: Fn()` is a Rust bound);
#   - a backticked `NAME` alone, only when it has a prefix APP_, PALADIN_,
#     TEST_, OTEL_ or RUST_, or a suffix _API_KEY, _URL, _TOKEN, _SECRET,
#     _ENDPOINT or _PASSWORD (so `MAX_RETRIES` is not a name).
#
# Where a read is taken from:
#   - Rust (*.rs under src, crates, tests, examples and benches): a string
#     literal that is exactly the name. Comments are not reads, and a name
#     inside a longer literal is not one;
#   - scripts/, .github/workflows, docker/, k8s/, Makefile and Dockerfile*
#     (not *.md, not full-line `#` comments): `$NAME`, `${NAME...}` and
#     `secrets.NAME`; in the Makefile also `$(NAME)`;
#   - the flat APP_* names that `Environment::with_prefix("APP")` maps onto
#     `Settings` fields (no nesting separator, so no other APP_* name is read
#     this way). They are listed in FLAT_KEYS below beside their field, and each
#     field must exist.
# This script and its allowlist are not counted as readers.
#
# Reads are collected into two sets. A Rust file with a `tests` directory in its
# relative path adds to the test set; every other reader adds to the product
# set. A name used on a docs page is satisfied by the product set. The test set
# satisfies one page only, docs/src/contributing/testing-guide.md
# (TEST_READ_PAGE below): a test literal shows that a test reads the name, not
# that the product does. Another page that names a test switch needs an
# allowlist entry with a reason.
#
# Two limits of this rule, neither of which the gate reports:
#   - a literal in an inline `#[cfg(test)]` module, or in a `tests.rs` or
#     `*_tests.rs` file under `src/`, still counts as a product read;
#   - a name that one command reads while a page offers it for another purpose
#     passes: the gate compares names, not what the reader does with them.
#
# Shell locals are not environment variables. Within one docs file a name is a
# local when it is assigned alone on its line (a leading `$ ` console prompt is
# ignored), or by `for` or `read`, is never
# exported in that file, and has none of the prefixes or suffixes above. PATH,
# HOME, PWD, USER and IFS are POSIX names and are never reported.
#
# Allowlist (scripts/check-doc-env.allowlist): one entry per line,
# `<path>|<NAME>|<reason>`, path relative to the root. An entry exempts that
# name in that file only, and says why the name is not a Paladin setting. A
# Paladin setting that nothing reads is removed from the docs, never listed.
#
# Failures, all collected before the verdict. Output carries paths, line numbers
# and names, never a value or a line of text.
#   UNREAD_ENV       `<path>:<line>: <NAME>`: nothing reads it, no entry covers it
#   ALLOW_MALFORMED  an allowlist line is not `<path>|<NAME>|<reason>`
#   ALLOW_NO_REASON  an entry has an empty reason (and exempts nothing)
#   STALE_ALLOW      an entry exempts nothing
#   FLAT_KEYS_STALE  a FLAT_KEYS name has no `pub` field in `Settings`
#   UNREADABLE_FILE  a docs or scanned file is not valid UTF-8 (exit 2)
#   ZERO_FILES       no docs file was found (exit 2)
#   ZERO_NAMES       no name was parsed from the docs (exit 2)
#   ZERO_READS       the product set is empty (exit 2)
# The exit-2 failures mean the comparison could not be trusted: a gate that
# reads nothing must never pass.
# After the FAIL line of an exit-1 run, one `FIX (<CODE>): ...` line per kind of
# failure present says how to fix or excuse it.
#
# Environment: DOC_ENV_ROOT (default: the repository root) is a test seam used
# by tests/scripts/check-doc-env_test.sh; it also relocates the allowlist.
#
# Usage:  ./scripts/check-doc-env.sh
# Exit:   0 clean, 1 findings or a bad/stale allowlist entry, 2 usage error or
#         one of the exit-2 failures above.

set -euo pipefail

WORKSPACE_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
ROOT="${DOC_ENV_ROOT:-${WORKSPACE_ROOT}}"

if [ "$#" -gt 0 ]; then
    echo "ERROR: unknown argument: $1" >&2
    echo "Usage: $0   (seam: DOC_ENV_ROOT)" >&2
    exit 2
fi
if ! command -v python3 >/dev/null 2>&1; then
    echo "ERROR: python3 is required for the gate." >&2
    exit 2
fi
if [ ! -d "${ROOT}" ]; then
    echo "ERROR: root is not a directory: ${ROOT}" >&2
    exit 2
fi

exec python3 -I - "${ROOT}" <<'PY'
import os
import re
import sys

ROOT = sys.argv[1]

ALLOWLIST_REL = "scripts/check-doc-env.allowlist"
SELF_RELS = ("scripts/check-doc-env.sh", ALLOWLIST_REL)
SETTINGS_REL = "src/config/settings.rs"

# The flat names of Environment::with_prefix("APP"), each beside the `Settings`
# field it maps to. APP_ENV is read as a literal and needs no entry here.
FLAT_KEYS = (
    ("APP_LLM_TYPE", "llm_type"),
    ("APP_LLM_URL", "llm_url"),
    ("APP_LLM_API_KEY", "llm_api_key"),
    ("APP_MAX_FILE_SIZE", "max_file_size"),
)

RUST_ROOTS = ("src", "crates", "tests", "examples", "benches")
# The one docs page that a read under a `tests` directory satisfies.
TEST_READ_PAGE = "docs/src/contributing/testing-guide.md"
OTHER_ROOTS = ("scripts", ".github/workflows", "docker", "k8s")
SKIP_DIRS = ("target", "node_modules", "__pycache__")

PREFIXES = ("APP_", "PALADIN_", "TEST_", "OTEL_", "RUST_")
SUFFIXES = ("_API_KEY", "_URL", "_TOKEN", "_SECRET", "_ENDPOINT", "_PASSWORD")
POSIX_NAMES = ("PATH", "HOME", "PWD", "USER", "IFS")

NAME = r"[A-Z][A-Z0-9_]*"
END = r"(?![A-Za-z0-9_])"

NAME_ONLY = re.compile(NAME)
DOLLAR = re.compile(r"\$(" + NAME + r")" + END)
BRACE = re.compile(r"\$\{[#!]?(" + NAME + r")" + END)
MAKE_PAREN = re.compile(r"\$\((" + NAME + r")\)")
SECRETS = re.compile(r"(?<![A-Za-z0-9_])secrets\.(" + NAME + r")" + END)

ASSIGN = re.compile(r"(?:^|(?<=[\s\"'`(]))(" + NAME + r")=(?!=)")
ENV_FLAG = re.compile(r"(?:^|(?<=[\s`]))(?:-e|--env)\s+(" + NAME + r")(?=\s|\\|`|$)")
RUST_ENV = re.compile(r"(?:env::var(?:_os)?\(|env!\()\s*\"(" + NAME + r")\"")
YAML_NAME = re.compile(r"^\s*-\s+name:\s*[\"']?(" + NAME + r")[\"']?\s*(?:#.*)?$")
# Two characters at least: `    F: Fn()` is a Rust bound, not a variable.
YAML_KEY = re.compile(r"^\s+[\"']?([A-Z][A-Z0-9_]+)[\"']?:(?:\s|$)")
BACKTICKED = re.compile(r"`(" + NAME + r")`")
EXPORT = re.compile(r"(?<![A-Za-z0-9_])export[ \t]+((?:-[A-Za-z]+[ \t]+)*)")

LOCAL_ASSIGN = re.compile(
    r"^\s*(?:\$\s+)?(?:(?:local|readonly|declare(?:\s+-[A-Za-z]+)?)\s+)?"
    r"(" + NAME + r")\+?="
)
FOR_LOOP = re.compile(r"(?<![A-Za-z0-9_])for\s+(" + NAME + r")\s+in" + END)
READ_CMD = re.compile(
    r"(?:^\s*|[;&|]\s*|(?<![A-Za-z0-9_])while\s+)(?:IFS=\S*\s+)?"
    r"read\s+(?:-[A-Za-z]+\s+(?:'[^']*'\s+)?)*((?:" + NAME + END + r"[ \t]*)+)"
)

RUST_START = re.compile(
    r"//|/\*|(?<![A-Za-z0-9_])[bc]?r#*\"|(?<![A-Za-z0-9_])[bc]?\"|(?<![A-Za-z0-9_])b?'"
)
RUST_STRING = re.compile(r'[bc]?"((?:[^"\\]|\\.)*)"', re.DOTALL)
RUST_RAW_HEAD = re.compile(r'[bc]?r(#*)"')
RUST_CHAR = re.compile(r"b?'(?:\\.[^'\n]*|[^\\'\n])'")
RUST_BLOCK_EDGE = re.compile(r"/\*|\*/")

unreadable = []


def rel(path):
    return os.path.relpath(path, ROOT).replace(os.sep, "/")


def read_text(path):
    try:
        with open(path, encoding="utf-8") as fh:
            return fh.read()
    except (OSError, UnicodeDecodeError):
        unreadable.append(rel(path))
        return None


def walk(top):
    base = os.path.join(ROOT, top)
    for dirpath, dirnames, filenames in os.walk(base):
        dirnames[:] = sorted(d for d in dirnames if d not in SKIP_DIRS)
        for name in sorted(filenames):
            path = os.path.join(dirpath, name)
            if not os.path.islink(path):
                yield path


def docs_files():
    found = []
    readme = os.path.join(ROOT, "README.md")
    if os.path.isfile(readme):
        found.append(readme)
    found.extend(p for p in walk("docs/src") if p.endswith(".md"))
    return found


def rust_literals(src):
    """The content of every string literal in `src`; comments are skipped."""
    pos = 0
    while True:
        match = RUST_START.search(src, pos)
        if match is None:
            return
        start = match.start()
        token = match.group(0)
        if token == "//":
            end = src.find("\n", start)
            pos = len(src) if end < 0 else end
        elif token == "/*":
            depth = 1
            pos = match.end()
            while depth:
                edge = RUST_BLOCK_EDGE.search(src, pos)
                if edge is None:
                    return
                depth += 1 if edge.group(0) == "/*" else -1
                pos = edge.end()
        elif token.endswith("'"):
            literal = RUST_CHAR.match(src, start)
            # No match is a lifetime such as 'a, not a literal.
            pos = match.end() if literal is None else literal.end()
        elif "r" in token:
            head = RUST_RAW_HEAD.match(src, start)
            close = src.find('"' + head.group(1), head.end())
            if close < 0:
                return
            yield src[head.end() : close]
            pos = close + 1 + len(head.group(1))
        else:
            literal = RUST_STRING.match(src, start)
            if literal is None:
                return
            yield literal.group(1)
            pos = literal.end()


def code_reads():
    """(product, test): the names read, excluding the flat APP_* names.

    A Rust file with a `tests` directory in its relative path adds to the test
    set; every other reader adds to the product set.
    """
    reads = set()
    test_reads = set()
    for top in RUST_ROOTS:
        for path in walk(top):
            if not path.endswith(".rs"):
                continue
            src = read_text(path)
            if src is None:
                continue
            target = test_reads if "tests" in rel(path).split("/")[:-1] else reads
            target.update(t for t in rust_literals(src) if NAME_ONLY.fullmatch(t))

    others = [p for top in OTHER_ROOTS for p in walk(top)]
    if os.path.isdir(ROOT):
        for name in sorted(os.listdir(ROOT)):
            path = os.path.join(ROOT, name)
            if (name == "Makefile" or name.startswith("Dockerfile")) and os.path.isfile(
                path
            ):
                others.append(path)
    for path in others:
        relative = rel(path)
        if relative in SELF_RELS or relative.endswith(".md"):
            continue
        src = read_text(path)
        if src is None:
            continue
        patterns = [DOLLAR, BRACE, SECRETS]
        if relative == "Makefile":
            patterns.append(MAKE_PAREN)
        for line in src.split("\n"):
            if line.lstrip().startswith("#"):
                continue
            for pattern in patterns:
                reads.update(pattern.findall(line))
    return reads, test_reads


def flat_reads():
    """(names, problems): the flat APP_* names whose `Settings` field exists."""
    path = os.path.join(ROOT, SETTINGS_REL)
    body = ""
    if os.path.isfile(path):
        src = read_text(path) or ""
        block = re.search(r"^pub struct Settings \{$(.*?)^\}", src, re.M | re.S)
        body = block.group(1) if block else ""
    names = set()
    problems = []
    for name, field in FLAT_KEYS:
        if re.search(r"^\s*pub " + field + r"\s*:", body, re.M):
            names.add(name)
        else:
            problems.append(
                f"FLAT_KEYS_STALE: {SETTINGS_REL}: {name}: "
                f"no pub field '{field}' in Settings"
            )
    return names, problems


def env_style(name):
    return name.startswith(PREFIXES) or name.endswith(SUFFIXES)


def word_end(line, index):
    """(end, open): where the shell word at `index` ends, and whether it is unclosed."""
    stack = []
    size = len(line)
    while index < size:
        char = line[index]
        top = stack[-1] if stack else ""
        if top == "'":
            if char == "'":
                stack.pop()
        elif char == "\\":
            if index + 1 == size and not stack:
                break
            index += 1
        elif top and char == top:
            stack.pop()
        elif line.startswith("$(", index):
            stack.append(")")
            index += 1
        elif line.startswith("${", index):
            stack.append("}")
            index += 1
        elif top == '"' or top == "`":
            pass
        elif not stack and (char.isspace() or char in ";&|"):
            break
        elif char in "\"'`":
            stack.append(char)
        elif char == "(":
            stack.append(")")
        index += 1
    return index, bool(stack)


def exported_names(line):
    """The names an `export` command on `line` names."""
    found = []
    for command in EXPORT.finditer(line):
        index = command.end()
        while index < len(line):
            word = re.compile(r"(" + NAME + r")(=|(?![A-Za-z0-9_]))").match(line, index)
            if word is None:
                break
            found.append(word.group(1))
            index = word.end()
            if word.group(2) == "=":
                index = word_end(line, index)[0]
            gap = re.compile(r"[ \t]+").match(line, index)
            if gap is None:
                break
            index = gap.end()
    return found


def shell_locals(lines):
    """Names that are only shell locals in this file."""
    assigned = set()
    exported = set()
    for line in lines:
        exported.update(exported_names(line))
        match = LOCAL_ASSIGN.match(line)
        if match:
            end, unclosed = word_end(line, match.end())
            rest = line[end:].strip()
            if unclosed or not rest or rest.startswith(("#", ";")):
                assigned.add(match.group(1))
        assigned.update(FOR_LOOP.findall(line))
        for group in READ_CMD.findall(line):
            assigned.update(group.split())
    return {n for n in assigned - exported if not env_style(n)}


def docs_names(lines):
    """Yield (line number, name) for every name the file uses."""
    local = shell_locals(lines)
    for number, line in enumerate(lines, start=1):
        found = exported_names(line)
        for pattern in (ASSIGN, ENV_FLAG, DOLLAR, BRACE, RUST_ENV, YAML_NAME, YAML_KEY):
            found.extend(pattern.findall(line))
        found.extend(n for n in BACKTICKED.findall(line) if env_style(n))
        for name in sorted(set(found)):
            if name.endswith("_") or name in POSIX_NAMES or name in local:
                continue
            yield number, name


def load_allowlist():
    entries = []
    problems = []
    path = os.path.join(ROOT, ALLOWLIST_REL)
    if not os.path.isfile(path):
        return entries, problems
    for number, line in enumerate((read_text(path) or "").split("\n"), start=1):
        if not line.strip() or line.lstrip().startswith("#"):
            continue
        parts = [p.strip() for p in line.split("|", 2)]
        if len(parts) != 3 or not parts[0] or not NAME_ONLY.fullmatch(parts[1]):
            problems.append(
                f"ALLOW_MALFORMED: {ALLOWLIST_REL}:{number}: "
                "want '<path>|<NAME>|<reason>'"
            )
            continue
        if not parts[2]:
            problems.append(
                f"ALLOW_NO_REASON: {ALLOWLIST_REL}:{number}: "
                f"'{parts[0]}|{parts[1]}' carries no reason"
            )
            continue
        entries.append(
            {"path": parts[0], "name": parts[1], "line": number, "used": False}
        )
    return entries, problems


def give_up(code, detail):
    print(f"{code}: {detail}")
    print(f"FAIL: {code}; a gate that reads nothing proves nothing")
    sys.exit(2)


def stop_if_unreadable():
    if not unreadable:
        return
    for name in sorted(set(unreadable)):
        print(f"UNREADABLE_FILE: {name}: not readable as UTF-8")
    print(f"FAIL: {len(set(unreadable))} unreadable file(s)")
    sys.exit(2)


docs = docs_files()
if not docs:
    give_up("ZERO_FILES", "no README.md and no *.md under docs/src")

used = []
for path in docs:
    text = read_text(path)
    if text is None:
        continue
    name = rel(path)
    used.extend((name, number, var) for number, var in docs_names(text.split("\n")))

reads, test_reads = code_reads()
flat, flat_problems = flat_reads()
entries, allow_problems = load_allowlist()
stop_if_unreadable()

if not used:
    give_up("ZERO_NAMES", f"no environment variable name in {len(docs)} docs file(s)")
if not reads:
    give_up("ZERO_READS", "no environment variable name read by the code")
reads |= flat

findings = []
for path, number, var in used:
    if var in reads or (path == TEST_READ_PAGE and var in test_reads):
        continue
    exempt = [e for e in entries if e["path"] == path and e["name"] == var]
    if exempt:
        for entry in exempt:
            entry["used"] = True
        continue
    findings.append((path, number, var))

findings.sort()
stale = [e for e in entries if not e["used"]]

for path, number, var in findings:
    print(f"UNREAD_ENV: {path}:{number}: {var}")
for problem in flat_problems + allow_problems:
    print(problem)
for entry in stale:
    print(
        f"STALE_ALLOW: {ALLOWLIST_REL}:{entry['line']}: "
        f"'{entry['path']}|{entry['name']}' exempts nothing"
    )

if findings or flat_problems or allow_problems or stale:
    print(
        f"FAIL: {len(findings)} use(s) of {len({f[2] for f in findings})} unread "
        f"name(s) in {len({f[0] for f in findings})} docs file(s); "
        f"{len(allow_problems)} bad allowlist line(s); {len(stale)} stale entr(ies); "
        f"{len(flat_problems)} stale flat key(s)"
    )
    # How to fix or excuse each kind of failure that is present (T-70-20). The
    # advice is fixed text: it carries no value and no line of a scanned file.
    problems = flat_problems + allow_problems
    advice = [
        (
            bool(findings),
            "UNREAD_ENV",
            "if the name is a Paladin setting, remove the name from the page or "
            "make the code read it. If it is not one (a name the reader chooses, "
            "a variable another tool reads, a switch only a test reads), excuse "
            f"it with a line '<path>|<NAME>|<reason>' in {ALLOWLIST_REL}",
        ),
        (
            any(p.startswith("ALLOW_MALFORMED") for p in problems),
            "ALLOW_MALFORMED",
            f"write the line in {ALLOWLIST_REL} as '<path>|<NAME>|<reason>', "
            "path relative to the repository root",
        ),
        (
            any(p.startswith("ALLOW_NO_REASON") for p in problems),
            "ALLOW_NO_REASON",
            "add a reason that says why the name is not a Paladin setting, or "
            "delete the entry",
        ),
        (
            bool(stale),
            "STALE_ALLOW",
            f"delete the entry from {ALLOWLIST_REL}: the page no longer uses the "
            "name, or the code reads it now",
        ),
        (
            any(p.startswith("FLAT_KEYS_STALE") for p in problems),
            "FLAT_KEYS_STALE",
            "remove the name from FLAT_KEYS in scripts/check-doc-env.sh, or "
            "restore the `pub` field in `Settings`",
        ),
    ]
    for present, code, text in advice:
        if present:
            print(f"FIX ({code}): {text}")
    sys.exit(1)

print(
    f"OK: {len(docs)} docs file(s), {len({u[2] for u in used})} name(s) documented, "
    f"{len(reads)} name(s) read by code, {len(entries)} allowlist entr(ies)"
)
PY

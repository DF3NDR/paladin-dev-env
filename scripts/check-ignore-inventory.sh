#!/usr/bin/env bash
# check-ignore-inventory.sh
#
# Offline, read-only gate that keeps the "Ignored tests" inventory of
# docs/src/contributing/testing-guide.md in step with the sources (Phase 70,
# DOCS-09, decision D-09). An `#[ignore]` test is skipped by a plain
# `cargo test` (CI opts in to only some of them), so a green run says nothing
# about it; the inventory is where a contributor finds which tests those are,
# what they need and how to run them. This gate compares the two in both
# directions. It builds nothing and runs no test.
#
# It checks completeness, keyed on (file, test name). It cannot tell a wrong
# "Needs" cell from a right one and only refuses an empty one.
#
# Scanned set (relative to the root): every `*.rs` file under crates/, src/ and
# tests/. Directories named `target` and symbolic links are skipped.
#
# What counts as an ignored test. Comments are removed and the contents of
# string and character literals are blanked first, so `#[ignore]` written in a
# comment, a doc example or a string is not a test. Then:
#   - `#[ignore]`, `#[ignore = "..."]` (also across lines) and
#     `#[cfg_attr(<cfg>, ignore)]` name the next `fn`, whether they stand before
#     or after the test attribute;
#   - an inner `#![ignore]` names the enclosing `fn`;
#   - `fn $name` in a `macro_rules!` body is a template, not a test. Each
#     invocation `<macro>!(name, ...)` of that macro is an ignored test called
#     `name` in the file that invokes it.
# Doctests in `ignore` rustdoc fences are not `#[ignore]` tests and are out of
# scope.
#
# Row format. Rows are read from every table between the two marker lines
#   <!-- BEGIN IGNORE INVENTORY -->
#   <!-- END IGNORE INVENTORY -->
# A row is a table line whose first two cells are backticked; the third cell is
# "Needs":
#   | `tests/integration/foo.rs` | `test_name` | what it needs |
# Rows outside the markers are not read.
#
# Failures, one `FAIL:` line each, all collected before the verdict:
#   MISSING_ROW        an ignored test has no row (a paste-ready row follows)
#   STALE_ROW          a row names a test that no longer exists or is no longer
#                      ignored
#   DUPLICATE_ROW      the same (file, test) is listed twice
#   EMPTY_NEEDS        a row has no "Needs" text
#   UNATTACHED_IGNORE  an ignore attribute, or a template invocation, from which
#                      no test name can be read
#   AMBIGUOUS_TEST     two ignored tests of one file share a name, so one row
#                      would stand for both
#   MARKER_ERROR       the guide is absent, or does not hold exactly one BEGIN
#                      marker followed by exactly one END marker (exit 2)
#   ZERO_FILES         no `.rs` file was found (exit 2)
#   ZERO_IGNORED       files were found but no ignored test (exit 2)
#   UNREADABLE_FILE    a scanned file or the guide is not valid UTF-8 (exit 2)
# The exit-2 failures mean the comparison could not be trusted: a gate that
# scans nothing must never pass.
#
# Environment: IGNORE_INVENTORY_ROOT (default: the repository root) is a test
# seam used by tests/scripts/check-ignore-inventory_test.sh.
#
# Usage:  ./scripts/check-ignore-inventory.sh
# Exit:   0 the inventory and the sources agree; 1 they differ; 2 usage error or
#         one of the exit-2 failures above.

set -euo pipefail

WORKSPACE_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
ROOT="${IGNORE_INVENTORY_ROOT:-${WORKSPACE_ROOT}}"

if [ "$#" -gt 0 ]; then
    echo "ERROR: unknown argument: $1" >&2
    echo "Usage: $0   (seam: IGNORE_INVENTORY_ROOT)" >&2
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

SCAN_ROOTS = ("crates", "src", "tests")
SKIP_DIRS = ("target",)
GUIDE_REL = "docs/src/contributing/testing-guide.md"
BEGIN_MARKER = "<!-- BEGIN IGNORE INVENTORY -->"
END_MARKER = "<!-- END IGNORE INVENTORY -->"
# Failures that mean the comparison itself could not be trusted.
PROBE_KINDS = ("MARKER_ERROR", "ZERO_FILES", "ZERO_IGNORED", "UNREADABLE_FILE")

RAW_PREFIX_RE = re.compile(r'[bc]?r(#*)"')
# A character literal; a lifetime ('a) does not match because no closing quote follows.
CHAR_LIT_RE = re.compile(r"'(?:\\.[^']*|[^\\'\n])'")
ATTR_RE = re.compile(r"#\s*(!?)\s*\[")
FN_RE = re.compile(r"(?<![A-Za-z0-9_])fn\s+(\$?(?:r#)?[A-Za-z_]\w*)")
QUALIFIER_RE = re.compile(
    r'(?:pub(?:\s*\([^)]*\))?|async|unsafe|const|default|extern(?:\s*"[^"]*")?|\$[A-Za-z_]\w*)'
    r"(?![A-Za-z0-9_])"
)
MACRO_RE = re.compile(r"(?<![A-Za-z0-9_])macro_rules\s*!\s*([A-Za-z_]\w*)\s*([{(\[])")
BACKTICKED_RE = re.compile(r"^`([^`]+)`$")
CLOSERS = {"{": "}", "(": ")", "[": "]"}


def scrub(src):
    """Same length as src, newlines kept: comments and literal contents become spaces."""
    n = len(src)
    out = list(src)
    i = 0

    def blank(a, b):
        for k in range(a, min(b, n)):
            if out[k] != "\n":
                out[k] = " "

    def end_of_string(start):
        j = start
        while j < n and src[j] != '"':
            j += 2 if src[j] == "\\" else 1
        return j

    while i < n:
        c = src[i]
        at_word_start = i == 0 or not (src[i - 1].isalnum() or src[i - 1] == "_")
        raw = RAW_PREFIX_RE.match(src, i) if c in "rbc" and at_word_start else None
        if src.startswith("//", i):
            j = src.find("\n", i)
            j = n if j < 0 else j
            blank(i, j)
            i = j
        elif src.startswith("/*", i):
            depth = 1
            j = i + 2
            while j < n and depth:
                if src.startswith("/*", j):
                    depth += 1
                    j += 2
                elif src.startswith("*/", j):
                    depth -= 1
                    j += 2
                else:
                    j += 1
            blank(i, j)
            i = j
        elif raw:
            close = '"' + raw.group(1)
            end = src.find(close, raw.end())
            end = n if end < 0 else end
            blank(raw.end(), end)
            i = end + len(close)
        elif c == '"':
            end = end_of_string(i + 1)
            blank(i + 1, end)
            i = end + 1
        elif c == "'":
            m = CHAR_LIT_RE.match(src, i)
            if m:
                blank(i + 1, m.end() - 1)
                i = m.end()
            else:  # a lifetime or a loop label
                i += 1
        else:
            i += 1
    return "".join(out)


def matching(code, start):
    """Index of the bracket closing code[start], or -1."""
    opener = code[start]
    closer = CLOSERS[opener]
    depth = 0
    for k in range(start, len(code)):
        if code[k] == opener:
            depth += 1
        elif code[k] == closer:
            depth -= 1
            if depth == 0:
                return k
    return -1


def split_top(text):
    """Splits on the commas that are not inside any bracket."""
    parts, depth, last = [], 0, 0
    for k, ch in enumerate(text):
        if ch in "([{":
            depth += 1
        elif ch in ")]}":
            depth -= 1
        elif ch == "," and depth == 0:
            parts.append(text[last:k])
            last = k + 1
    parts.append(text[last:])
    return parts


def is_ignore(body):
    text = body.strip()
    if re.match(r"ignore\s*(?:=|$)", text):
        return True
    m = re.match(r"cfg_attr\s*\(", text)
    if m and text.endswith(")"):
        # The first argument is the predicate; the rest are attributes.
        return any(is_ignore(arg) for arg in split_top(text[m.end() : -1])[1:])
    return False


def fn_after(code, pos):
    """The fn named by an outer attribute ending at pos, or None."""
    while True:
        while pos < len(code) and code[pos].isspace():
            pos += 1
        attr = ATTR_RE.match(code, pos)
        if attr:
            end = matching(code, attr.end() - 1)
            if end < 0:
                return None
            pos = end + 1
            continue
        named = FN_RE.match(code, pos)
        if named:
            return named.group(1)
        qualifier = QUALIFIER_RE.match(code, pos)
        if not qualifier:
            return None
        pos = qualifier.end()


def fn_around(code, pos):
    """The fn whose body directly holds pos, or None."""
    depth = 0
    brace = -1
    for k in range(pos - 1, -1, -1):
        if code[k] == "}":
            depth += 1
        elif code[k] == "{":
            if depth == 0:
                brace = k
                break
            depth -= 1
    if brace < 0:
        return None
    for named in reversed(list(FN_RE.finditer(code, 0, brace))):
        nesting = 0
        for k in range(named.end(), brace + 1):
            ch = code[k]
            if ch in "([":
                nesting += 1
            elif ch in ")]":
                nesting -= 1
            elif ch == "{" and nesting == 0:
                return named.group(1) if k == brace else None
    return None


def line_of(code, pos):
    return code.count("\n", 0, pos) + 1


def scan_file(path, code, ignored, templates, problems):
    """Adds (path, name) -> [line, ...] to ignored and macro templates to templates."""
    macros = []
    for m in MACRO_RE.finditer(code):
        end = matching(code, m.end() - 1)
        macros.append((m.start(), len(code) if end < 0 else end, m.group(1), m.end()))

    for attr in ATTR_RE.finditer(code):
        end = matching(code, attr.end() - 1)
        if end < 0 or not is_ignore(code[attr.end() : end]):
            continue
        line = line_of(code, attr.start())
        name = fn_around(code, attr.start()) if attr.group(1) else fn_after(code, end + 1)
        if name is None:
            problems.append(
                ("UNATTACHED_IGNORE", path, line, "", "no test name can be read from this ignore")
            )
        elif not name.startswith("$"):
            ignored.setdefault((path, name), []).append(line)
        else:
            owner = [m for m in macros if m[0] <= attr.start() <= m[1]]
            first_argument = re.compile(r"\s*\(\s*%s\s*:\s*ident\b" % re.escape(name))
            if owner and first_argument.match(code, owner[-1][3]):
                templates.append(owner[-1][2])
            else:
                problems.append(
                    (
                        "UNATTACHED_IGNORE",
                        path,
                        line,
                        "",
                        "a template test name that is not the macro's first ident argument",
                    )
                )


def scan_invocations(path, code, names, ignored, problems):
    for macro in sorted(names):
        for call in re.finditer(r"(?<![A-Za-z0-9_])%s\s*!\s*[(\[{]" % re.escape(macro), code):
            argument = re.compile(r"\s*([A-Za-z_]\w*)\s*[,)\]}]").match(code, call.end())
            line = line_of(code, call.start())
            if argument:
                ignored.setdefault((path, argument.group(1)), []).append(line)
            else:
                problems.append(
                    (
                        "UNATTACHED_IGNORE",
                        path,
                        line,
                        "",
                        "the test name of this %s! invocation cannot be read" % macro,
                    )
                )


def rust_files():
    found = []
    for root in SCAN_ROOTS:
        for dirpath, dirnames, filenames in os.walk(os.path.join(ROOT, root)):
            dirnames[:] = sorted(d for d in dirnames if d not in SKIP_DIRS)
            for name in sorted(filenames):
                path = os.path.join(dirpath, name)
                if name.endswith(".rs") and os.path.isfile(path) and not os.path.islink(path):
                    found.append(os.path.relpath(path, ROOT).replace(os.sep, "/"))
    return found


def read_utf8(path, problems):
    try:
        with open(os.path.join(ROOT, path), "r", encoding="utf-8") as handle:
            return handle.read()
    except UnicodeDecodeError:
        problems.append(("UNREADABLE_FILE", path, 0, "", "not valid UTF-8"))
        return None


def guide_rows(problems):
    """[(line, path, name, needs)] between the markers, or None when they are broken."""
    if not os.path.isfile(os.path.join(ROOT, GUIDE_REL)):
        problems.append(("MARKER_ERROR", GUIDE_REL, 0, "", "the guide does not exist"))
        return None
    text = read_utf8(GUIDE_REL, problems)
    if text is None:
        return None
    lines = text.split("\n")
    begins = [i for i, line in enumerate(lines) if line.strip() == BEGIN_MARKER]
    ends = [i for i, line in enumerate(lines) if line.strip() == END_MARKER]
    if len(begins) != 1 or len(ends) != 1 or begins[0] > ends[0]:
        problems.append(
            (
                "MARKER_ERROR",
                GUIDE_REL,
                0,
                "",
                "want one '%s' line followed by one '%s' line, found %d and %d"
                % (BEGIN_MARKER, END_MARKER, len(begins), len(ends)),
            )
        )
        return None
    rows = []
    for index in range(begins[0] + 1, ends[0]):
        line = lines[index].strip()
        if not line.startswith("|"):
            continue
        cells = [cell.strip() for cell in re.split(r"(?<!\\)\|", line)[1:]]
        if line.endswith("|"):
            cells = cells[:-1]
        if len(cells) < 2:
            continue
        path, name = BACKTICKED_RE.match(cells[0]), BACKTICKED_RE.match(cells[1])
        if path and name:
            needs = cells[2] if len(cells) > 2 else ""
            rows.append((index + 1, path.group(1), name.group(1), needs))
    return rows


def main():
    problems = []  # (kind, path, line, name, detail)
    ignored = {}
    templates = []

    files = rust_files()
    codes = {}
    for path in files:
        text = read_utf8(path, problems)
        if text is not None:
            codes[path] = scrub(text)
    for path, code in codes.items():
        scan_file(path, code, ignored, templates, problems)
    for path, code in codes.items():
        scan_invocations(path, code, set(templates), ignored, problems)

    if not files:
        problems.append(("ZERO_FILES", "", 0, "", "no .rs file under crates, src, tests"))
    elif not ignored:
        problems.append(("ZERO_IGNORED", "", 0, "", "no ignored test in %d .rs file(s)" % len(files)))

    for (path, name), lines in ignored.items():
        if len(lines) > 1:
            where = ", ".join(str(line) for line in lines)
            problems.append(
                ("AMBIGUOUS_TEST", path, lines[0], name, "%s is ignored at lines %s" % (name, where))
            )

    rows = guide_rows(problems)
    if rows is not None:
        listed = {}
        for line, path, name, needs in rows:
            listed.setdefault((path, name), []).append(line)
            if not needs:
                problems.append(
                    ("EMPTY_NEEDS", GUIDE_REL, line, name, "%s %s has no Needs text" % (path, name))
                )
        for (path, name), lines in listed.items():
            for line in lines[1:]:
                problems.append(
                    (
                        "DUPLICATE_ROW",
                        GUIDE_REL,
                        line,
                        name,
                        "%s %s is already listed at line %d" % (path, name, lines[0]),
                    )
                )
            if (path, name) not in ignored:
                if os.path.isfile(os.path.join(ROOT, path)):
                    reason = "no ignored test of that name in the file"
                else:
                    reason = "the file does not exist"
                problems.append(
                    ("STALE_ROW", GUIDE_REL, lines[0], name, "%s %s: %s" % (path, name, reason))
                )
        for (path, name), lines in ignored.items():
            if (path, name) not in listed:
                problems.append(
                    (
                        "MISSING_ROW",
                        path,
                        lines[0],
                        name,
                        "not in the inventory; paste this row and fill in Needs:\n"
                        "| `%s` | `%s` |  |" % (path, name),
                    )
                )

    if not problems:
        print(
            "OK: %d ignored test(s) in %d file(s), %d macro template(s), 0 findings "
            "(%d .rs file(s) scanned)"
            % (len(ignored), len({key[0] for key in ignored}), len(templates), len(files))
        )
        return 0

    for kind, path, line, _name, detail in sorted(problems):
        where = "%s:%d: " % (path, line) if line else ("%s: " % path if path else "")
        print("FAIL: %s: %s%s" % (kind, where, detail))
    print(
        "SUMMARY: %d finding(s); %d ignored test(s) in the sources, %d .rs file(s) scanned"
        % (len(problems), len(ignored), len(files))
    )
    return 2 if any(problem[0] in PROBE_KINDS for problem in problems) else 1


sys.exit(main())
PY

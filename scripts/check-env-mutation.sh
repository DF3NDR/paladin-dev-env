#!/usr/bin/env bash
# check-env-mutation.sh
#
# Offline, read-only, static gate that holds the tree at zero process-environment
# mutations (Phase 69, HYG-07, decision D-10). `std::env::set_var` and
# `std::env::remove_var` change process-global state: in a multi-threaded test run
# one test's mutation is visible to every other test, and the conversion work of
# Phase 69 replaces them with injected lookups (plan 69-01's EnvLookup seam). The
# conversion is only durable if a NEW call cannot quietly return, so this gate
# fails on every occurrence. It builds nothing and reads only `*.rs` files, so it
# can live in `make check-gates` once the tree is clean (plan 69-16 wires it).
#
# Scope (relative to the root): every `*.rs` file under
#   src/        required
#   tests/      required
#   crates/     required
#   benches/    scanned when present
# Directories named `target` are skipped (build output, not source); symbolic
# links are skipped. `examples/` is excluded on purpose: the examples demonstrate
# the user-facing environment contract and D-10 names `src`, `tests` and `crates`.
#
# Rule, ENV_MUTATION. After removing `//` line comments (doc comments `///` and
# `//!` included) and `/* */` block comments (nested, as Rust allows), a
# word-boundary occurrence of the identifier `set_var` or `remove_var` is a
# finding, wherever it sits: a call, a call split across lines, a `use` import
# (an alias imported with `use std::env::set_var as sv;` is caught at the import),
# a `macro_rules!` body, or code inside `#[cfg(test)]`. Word boundary means the
# neighbours are not identifier characters, so `offset_variance` and
# `test_set_var_count` are not findings. String literals are NOT stripped (they are
# only lexed, so that a `//` inside a string does not start a comment): a mention
# of the word inside a string is a finding unless allowlisted. Each finding is
#
#   FAIL: ENV_MUTATION: <path>:<line>: process environment mutated outside scripts/check-env-mutation.allowlist
#
# at the line holding the identifier. The output carries path and line only and
# NEVER the argument values: a log line is a place a credential must not land.
#
# Allowlist (<root>/scripts/check-env-mutation.allowlist): one entry per line,
# `<path>|<snippet>|<reason>`, path relative to the root, snippet normally the name
# of the variable. An entry exempts only findings in that exact path whose source
# line contains the snippet, so a SECOND call on another line of the same file
# still fails: the exemption is per line, never per file, directory or keyword.
# Every entry needs a reason a reviewer can check. A line without three fields is
# ALLOW_MALFORMED, an empty reason is ALLOW_NO_REASON, and an entry that exempts
# nothing is STALE_ALLOW (an allowlist that outlives its call would hide the next
# one). Blank lines and lines starting with `#` are ignored; the reason is
# everything after the second `|`. A missing allowlist file means no entries.
# Plan 69-02 ships the file with the format header only; 69-16 adds the entries.
#
# Missing target. A required root that is absent, or a scan that finds zero `.rs`
# files, is the named failure PROBE_TARGET_MISSING (exit 2), never a silent pass:
# a probe that scans nothing proves nothing, and a layout change must not turn this
# gate into a pass.
#
# Output: line 1 is the status token (`STATUS: OK`, `STATUS: FAIL` or
# `STATUS: PROBE_TARGET_MISSING`), then one `FAIL:` line per finding
# (ENV_MUTATION, STALE_ALLOW, ALLOW_MALFORMED, ALLOW_NO_REASON), then a summary
# line. Allowlist findings print the allowlist path and line number, never the
# entry text.
#
# Environment: ENV_MUTATION_ROOT (default: the repository root) is a test seam
# used by tests/scripts/check-env-mutation_test.sh.
#
# Usage:  ./scripts/check-env-mutation.sh
# Exit:   0 clean, 1 findings or a bad/stale allowlist entry, 2 usage error or
#         PROBE_TARGET_MISSING.

set -euo pipefail

WORKSPACE_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
ROOT="${ENV_MUTATION_ROOT:-${WORKSPACE_ROOT}}"

if [ "$#" -gt 0 ]; then
    echo "ERROR: unknown argument: $1" >&2
    echo "Usage: $0   (seam: ENV_MUTATION_ROOT)" >&2
    exit 2
fi
if ! command -v python3 >/dev/null 2>&1; then
    echo "ERROR: python3 is required for the probe." >&2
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

REQUIRED_ROOTS = ("src", "tests", "crates")
OPTIONAL_ROOTS = ("benches",)
SKIP_DIRS = ("target",)
ALLOWLIST_REL = "scripts/check-env-mutation.allowlist"

IDENT_RE = re.compile(r"(?<![A-Za-z0-9_])(?:set_var|remove_var)(?![A-Za-z0-9_])")
RAW_PREFIX_RE = re.compile(r'b?r(#*)"')
# A character literal; a lifetime ('a) does not match because no closing quote follows.
CHAR_LIT_RE = re.compile(r"'(?:\\.[^']*|[^\\'])'")


def strip_comments(src):
    """Same length as src: comments become spaces, newlines are kept.

    Strings, raw strings and char literals are lexed (so a // or a quote inside
    one is not misread) but their text is kept.
    """
    n = len(src)
    out = list(src)
    i = 0

    def blank(a, b):
        for k in range(a, b):
            if out[k] != "\n":
                out[k] = " "

    while i < n:
        c = src[i]
        if c == "/" and i + 1 < n and src[i + 1] == "/":
            j = src.find("\n", i)
            j = n if j < 0 else j
            blank(i, j)
            i = j
        elif c == "/" and i + 1 < n and src[i + 1] == "*":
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
        elif c in "rb" and (i == 0 or not (src[i - 1].isalnum() or src[i - 1] == "_")) and (
            RAW_PREFIX_RE.match(src, i) or src.startswith('b"', i)
        ):
            m = RAW_PREFIX_RE.match(src, i)
            if m:
                close = '"' + m.group(1)
                ce = src.find(close, m.end())
                i = n if ce < 0 else ce + len(close)
            else:  # b"..."
                j = i + 2
                while j < n and src[j] != '"':
                    j += 2 if src[j] == "\\" else 1
                i = min(n, j + 1)
        elif c == '"':
            j = i + 1
            while j < n and src[j] != '"':
                j += 2 if src[j] == "\\" else 1
            i = min(n, j + 1)
        elif c == "'":
            m = CHAR_LIT_RE.match(src, i)
            i = m.end() if m else i + 1  # a lifetime or label when no match
        else:
            i += 1
    return "".join(out)


def rust_files(base):
    found = []
    for dirpath, dirnames, filenames in os.walk(base):
        dirnames[:] = sorted(d for d in dirnames if d not in SKIP_DIRS)
        for name in sorted(filenames):
            if not name.endswith(".rs"):
                continue
            path = os.path.join(dirpath, name)
            if os.path.islink(path) or not os.path.isfile(path):
                continue
            found.append(path)
    return found


def load_allowlist():
    """(entries, problems) from <root>/scripts/check-env-mutation.allowlist."""
    entries = []
    problems = []
    path = os.path.join(ROOT, ALLOWLIST_REL)
    if not os.path.isfile(path):
        return entries, problems
    with open(path, "r", encoding="utf-8", errors="replace") as fh:
        for number, raw in enumerate(fh, start=1):
            line = raw.rstrip("\n")
            if not line.strip() or line.lstrip().startswith("#"):
                continue
            parts = line.split("|", 2)
            if len(parts) != 3 or not parts[0].strip() or not parts[1].strip():
                problems.append(
                    "FAIL: ALLOW_MALFORMED: %s:%d: want '<path>|<snippet>|<reason>'"
                    % (ALLOWLIST_REL, number)
                )
                continue
            if not parts[2].strip():
                problems.append(
                    "FAIL: ALLOW_NO_REASON: %s:%d: entry carries no reason"
                    % (ALLOWLIST_REL, number)
                )
                continue
            entries.append(
                {"path": parts[0].strip(), "snippet": parts[1].strip(), "line": number, "used": 0}
            )
    return entries, problems


def rel(path):
    return os.path.relpath(path, ROOT).replace(os.sep, "/")


def main():
    missing = []
    bases = []
    for name in REQUIRED_ROOTS:
        if os.path.isdir(os.path.join(ROOT, name)):
            bases.append(name)
        else:
            missing.append(name + " (required root absent)")
    for name in OPTIONAL_ROOTS:
        if os.path.isdir(os.path.join(ROOT, name)):
            bases.append(name)

    files = []
    for name in bases:
        files.extend(rust_files(os.path.join(ROOT, name)))
    if not files and not missing:
        missing.append("no .rs file found under src, tests, crates")

    entries, problems = load_allowlist()
    findings = []
    allowlisted = 0
    for path in files:
        name = rel(path)
        with open(path, "r", encoding="utf-8", errors="replace") as fh:
            src = fh.read()
        lines = src.split("\n")
        code = strip_comments(src)
        for m in IDENT_RE.finditer(code):
            line = code.count("\n", 0, m.start()) + 1
            text = lines[line - 1] if line <= len(lines) else ""
            exempt = [e for e in entries if e["path"] == name and e["snippet"] in text]
            if exempt:
                for entry in exempt:
                    entry["used"] += 1
                allowlisted += 1
                continue
            findings.append((name, line))
    stale = [e for e in entries if e["used"] == 0]

    if missing:
        status = "PROBE_TARGET_MISSING"
    elif findings or problems or stale:
        status = "FAIL"
    else:
        status = "OK"
    print("STATUS: " + status)
    for m in missing:
        print("FAIL: PROBE_TARGET_MISSING: " + m)
    for name, line in findings:
        print(
            "FAIL: ENV_MUTATION: %s:%d: process environment mutated outside "
            "scripts/check-env-mutation.allowlist" % (name, line)
        )
    for line in problems:
        print(line)
    for entry in stale:
        print(
            "FAIL: STALE_ALLOW: %s:%d: entry exempts nothing" % (ALLOWLIST_REL, entry["line"])
        )
    if status == "OK":
        print(
            "OK: %d file(s) scanned, 0 process-env mutation(s) (allowlisted: %d)"
            % (len(files), allowlisted)
        )
        return 0
    print(
        "FAIL: %d process-env mutation(s) in %d file(s); %d stale and %d bad allowlist "
        "line(s); %d probe target(s) missing"
        % (
            len(findings),
            len({f[0] for f in findings}),
            len(stale),
            len(problems),
            len(missing),
        )
    )
    return 2 if missing else 1


sys.exit(main())
PY

#!/usr/bin/env bash
# check-cli-name.sh
#
# Offline, read-only, static gate that keeps the command-line tool's name right
# (Phase 70, DOCS-11, D-10, D-22). The installed command is `paladin-cli`;
# `paladin` is the daemon binary. A reader who copies `paladin agent run` runs
# something else, or nothing.
#
# Rule, CLI_NAME. A finding is either
#   - the word `paladin`, then one or more spaces, tabs or non-breaking spaces,
#     then a subcommand, `--help` or `--version`. The character before `paladin`
#     must not be a word character or one of `- . : = @`, and the character after
#     the subcommand must not be a word character or `-`; or
#   - `--bin paladin` followed, on the same line, by ` -- <subcommand>`.
# Matching is case-sensitive, so the product name `Paladin` is never a finding.
# Silent by construction: `kubectl ... -n paladin`, `--bin paladin` for the
# daemon, `paladin --config`, `use paladin::`, `paladin-cli ...`.
#
# The subcommands are read from the `Commands` enum in src/bin/paladin-cli.rs
# (variant lines at four spaces of indentation, PascalCase to kebab-case, a
# `#[command(name = "...")]` above a variant taking precedence), so a new
# subcommand is covered without editing this file.
#
# Rule, COMMAND_NAME. The `#[command(name = "...")]` on `struct Cli` in the same
# file must be `paladin-cli`: it is what `--version` prints.
#
# Scope (relative to the root):
#   README.md, crates/*/README.md
#   docs/src/              required
#   examples/              required
#   k8s/
#   src/application/cli/   required
#   src/bin/paladin-cli.rs
# Directories named `target`, symbolic links and files holding a NUL byte are
# skipped. CHANGELOG.md and MIGRATION.md are out of scope: their older sections
# record what a released version did. tests/ is out of scope: a test may hold the
# old text on purpose, to assert it is gone or to test a formatter.
#
# The guard reads command invocations, not prose, and does not check that the
# rest of a command line is valid.
#
# Missing target. SUBCOMMANDS_UNREADABLE: the binary source, its `Commands` enum
# or every variant of it is missing. ZERO_FILES: a required directory yields no
# file, or nothing at all is found to scan. Both exit 2, never a silent pass.
#
# Output: one `FAIL:` line per finding
#   FAIL: CLI_NAME: <path>:<line>: bare `paladin` command; the installed command is paladin-cli
#   FAIL: COMMAND_NAME: src/bin/paladin-cli.rs: ...
#   FAIL: SUBCOMMANDS_UNREADABLE: ...
#   FAIL: ZERO_FILES: ...
# then one summary line, `OK: ...` or `FAILED: ...`.
#
# Environment: CLI_NAME_ROOT (default: the repository root) is a test seam used
# by tests/scripts/check-cli-name_test.sh.
#
# Usage:  ./scripts/check-cli-name.sh
# Exit:   0 clean, 1 findings, 2 usage error, SUBCOMMANDS_UNREADABLE or
#         ZERO_FILES.

set -euo pipefail

WORKSPACE_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
ROOT="${CLI_NAME_ROOT:-${WORKSPACE_ROOT}}"

if [ "$#" -gt 0 ]; then
    echo "ERROR: unknown argument: $1" >&2
    echo "Usage: $0   (seam: CLI_NAME_ROOT)" >&2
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

BIN_REL = "src/bin/paladin-cli.rs"
EXPECTED_NAME = "paladin-cli"
REQUIRED_DIRS = ("docs/src", "examples", "src/application/cli")
OPTIONAL_DIRS = ("k8s",)
SKIP_DIRS = ("target",)

NAME_ATTR_RE = re.compile(r'#\[command\([^\]]*?\bname\s*=\s*"([^"]*)"')
ENUM_RE = re.compile(r"^(?:pub(?:\([a-z]+\))? )?enum Commands\b[^{]*\{", re.M)
STRUCT_RE = re.compile(r"^(?:pub(?:\([a-z]+\))? )?struct Cli\b", re.M)
VARIANT_RE = re.compile(r"^    ([A-Z][A-Za-z0-9]*)\s*(?:\{|\(|,|$)")


def kebab(name):
    return re.sub(r"(?<=[a-z0-9])(?=[A-Z])|(?<=[A-Z])(?=[A-Z][a-z])", "-", name).lower()


def read_text(path):
    """The file's text, or None for a file holding a NUL byte."""
    with open(path, "rb") as fh:
        data = fh.read()
    if b"\0" in data:
        return None
    return data.decode("utf-8", errors="replace")


def subcommands(source):
    """The subcommand names declared by `enum Commands`, or [] when unreadable."""
    start = ENUM_RE.search(source)
    if not start:
        return []
    names = []
    override = None
    for line in source[start.end():].split("\n"):
        if line.startswith("}"):
            return names
        if line.startswith("    #["):
            attr = NAME_ATTR_RE.search(line)
            if attr:
                override = attr.group(1)
            continue
        variant = VARIANT_RE.match(line)
        if variant:
            names.append(override or kebab(variant.group(1)))
            override = None
    return []  # the enum is never closed


def command_name(source):
    """The clap name on `struct Cli`, or None when there is none."""
    struct = STRUCT_RE.search(source)
    if not struct:
        return None
    attributes = []
    for line in reversed(source[: struct.start()].split("\n")[:-1]):
        if not line.startswith(("#[", "///")):
            break
        attributes.append(line)
    attr = NAME_ATTR_RE.search("\n".join(reversed(attributes)))
    return attr.group(1) if attr else None


def files_under(rel_dir):
    found = []
    for dirpath, dirnames, filenames in os.walk(os.path.join(ROOT, rel_dir)):
        dirnames[:] = sorted(d for d in dirnames if d not in SKIP_DIRS)
        for name in sorted(filenames):
            path = os.path.join(dirpath, name)
            if os.path.islink(path) or not os.path.isfile(path):
                continue
            found.append(path)
    return found


def readmes():
    found = []
    top = os.path.join(ROOT, "README.md")
    if os.path.isfile(top):
        found.append(top)
    crates = os.path.join(ROOT, "crates")
    if os.path.isdir(crates):
        for name in sorted(os.listdir(crates)):
            path = os.path.join(crates, name, "README.md")
            if os.path.isfile(path):
                found.append(path)
    return found


def rel(path):
    return os.path.relpath(path, ROOT).replace(os.sep, "/")


def main():
    missing = []
    findings = []

    files = readmes()
    for name in REQUIRED_DIRS:
        under = files_under(name)
        if not under:
            missing.append("FAIL: ZERO_FILES: %s: required directory yields no file" % name)
        files.extend(under)
    for name in OPTIONAL_DIRS:
        files.extend(files_under(name))
    if not files:
        missing.append("FAIL: ZERO_FILES: no file found to scan")

    bin_path = os.path.join(ROOT, BIN_REL)
    source = read_text(bin_path) if os.path.isfile(bin_path) else None
    names = []
    if source is None:
        missing.append("FAIL: SUBCOMMANDS_UNREADABLE: %s: not found or not text" % BIN_REL)
    else:
        files.append(bin_path)
        names = subcommands(source)
        if not names:
            missing.append(
                "FAIL: SUBCOMMANDS_UNREADABLE: %s: no variant read from `enum Commands`"
                % BIN_REL
            )
        declared = command_name(source)
        if declared != EXPECTED_NAME:
            findings.append(
                "FAIL: COMMAND_NAME: %s: the clap command name is %s, not %s"
                % (BIN_REL, repr(declared) if declared else "not set", EXPECTED_NAME)
            )

    scanned = 0
    if names:
        words = sorted(set(names) | {"--help", "--version"}, key=len, reverse=True)
        sub = "|".join(re.escape(word) for word in words)
        bare = re.compile(
            r"(?<![\w\-.:=@])paladin[ \t\u00a0]+(?:%s)(?![\w\-])" % sub
        )
        via_cargo = re.compile(
            r"--bin[ =]paladin(?![\w\-]).*? -- (?:%s)(?![\w\-])" % sub
        )
        for path in files:
            text = read_text(path)
            if text is None:
                continue
            scanned += 1
            for number, line in enumerate(text.split("\n"), start=1):
                if bare.search(line) or via_cargo.search(line):
                    findings.append(
                        "FAIL: CLI_NAME: %s:%d: bare `paladin` command; the installed "
                        "command is %s" % (rel(path), number, EXPECTED_NAME)
                    )

    for line in missing + findings:
        print(line)
    if missing:
        print("FAILED: the probe target is missing; nothing is proven")
        return 2
    if findings:
        print(
            "FAILED: %d finding(s) in %d file(s) scanned, %d subcommands"
            % (len(findings), scanned, len(names))
        )
        return 1
    print(
        "OK: %d files scanned, %d subcommands, command name %s"
        % (scanned, len(names), EXPECTED_NAME)
    )
    return 0


sys.exit(main())
PY

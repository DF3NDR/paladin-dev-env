#!/usr/bin/env bash
# check-key-shapes.sh
#
# Offline, read-only gate that fails when a credential-shaped literal is
# committed anywhere in the tracked tree (Phase 59, GATE-08). The pre-commit
# gitleaks hook scans staged files only, so CI's `pre-commit run --all-files`
# scans nothing, and the v0.11.1 retrospective's complete key literal sat in an
# archival document for a release. This gate reads every tracked file on every
# run, `.planning/` included.
#
# Scanned set: every path listed by `git ls-files -z` under the root, except
# Cargo.lock and any file that is not valid UTF-8 (skipped, never a crash).
# Symbolic links and entries missing from the work tree are skipped. Paths are
# read NUL-separated and handed to Python as data, never to a shell, and
# nothing here uses `eval`, so a crafted tracked filename cannot inject a
# command.
#
# Shapes (named classes, defined once in the SHAPES table below): AWS access
# key id, OpenAI project key, Anthropic key, generic sk- key, GitHub token,
# Slack token, Google API key, PEM private-key header, z.ai-style key and JWT.
# A match is reported as
#
#   FAIL: KEY_SHAPE: <path>:<line>: <shape-name> (<first 6 chars>...)
#
# and NEVER the full value: a log line is a place a credential must not land
# (T-59-24). The same rule holds for STALE_ALLOW and ALLOW_NO_REASON lines.
#
# Allowlist (default scripts/check-key-shapes.allowlist, override with
# KEY_SHAPES_ALLOWLIST): one entry per line, `<path>|<literal>|<reason>`, path
# relative to the root, literal the exact matched text. A hit is exempt only
# when that exact literal appears in an entry for that exact path, so a NEW
# real key added to a file that already has an exempt literal still fails.
# Whole files, directories and keywords cannot be exempted. An entry with no
# reason is ALLOW_NO_REASON, a line without two separators is ALLOW_MALFORMED,
# and an entry that exempts no hit is STALE_ALLOW (an allowlist that outlives
# its literal would hide the next real one). If the allowlist is itself a
# tracked file, a match on one of its own entry lines is exempt only when it is
# that entry's literal field; the same text in a comment or a reason still fails.
#
# Output: line 1 is the status token `STATUS: OK` or `STATUS: FAIL` (or the
# named failure), then one `FAIL:` line per finding, then a summary line:
#   OK: <N> file(s) scanned, 0 credential key shape(s) (allowlisted: <K>)
#   FAIL: <M> credential key shape(s) in <F> file(s)[; <S> STALE_ALLOW ...]
# Named failures: KEY_SHAPE, STALE_ALLOW, ALLOW_MALFORMED, ALLOW_NO_REASON,
# NO_TRACKED_FILES (a repository with zero tracked files proves nothing),
# GIT_MISSING (no git, or the root is not a git work tree).
#
# Environment: KEY_SHAPES_ROOT (default: the repository root) and
# KEY_SHAPES_ALLOWLIST are test seams used by tests/scripts/check-key-shapes_test.sh.
#
# Usage:  ./scripts/check-key-shapes.sh
# Exit:   0 clean, 1 findings or a bad/stale allowlist entry, 2 usage error,
#         GIT_MISSING or NO_TRACKED_FILES.

set -euo pipefail

WORKSPACE_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
ROOT="${KEY_SHAPES_ROOT:-${WORKSPACE_ROOT}}"
ALLOWLIST="${KEY_SHAPES_ALLOWLIST:-${WORKSPACE_ROOT}/scripts/check-key-shapes.allowlist}"

if [ "$#" -gt 0 ]; then
    echo "ERROR: unknown argument: $1" >&2
    echo "Usage: $0   (seams: KEY_SHAPES_ROOT, KEY_SHAPES_ALLOWLIST)" >&2
    exit 2
fi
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

exec python3 -I - "${ROOT}" "${ALLOWLIST}" <<'PY'
import os
import re
import subprocess
import sys

root, allowlist_path = sys.argv[1:3]
sys.stdout.reconfigure(encoding="utf-8")

# Each shape is (name, compiled regex). A character class a token may contain
# is never followed by one more of the same class (the lookarounds), so a
# longer token is one hit rather than a prefix hit.
SHAPES = [
    # AWS access key id: AKIA plus exactly 16 uppercase alphanumerics.
    (
        "aws-access-key-id",
        re.compile(r"(?<![A-Za-z0-9])AKIA[0-9A-Z]{16}(?![A-Za-z0-9])"),
    ),
    # OpenAI project key: sk-proj- plus 20 or more key characters.
    (
        "openai-project-key",
        re.compile(r"(?<![A-Za-z0-9])sk-proj-[A-Za-z0-9_-]{20,}"),
    ),
    # Anthropic key: sk-ant- plus 16 or more of [A-Za-z0-9_-].
    (
        "anthropic-key",
        re.compile(r"(?<![A-Za-z0-9])sk-ant-[A-Za-z0-9_-]{16,}"),
    ),
    # Generic sk- key: sk- plus 32 or more alphanumerics (a dash ends it, so
    # the two classes above are never double-counted as this one).
    (
        "generic-sk-key",
        re.compile(r"(?<![A-Za-z0-9])sk-[A-Za-z0-9]{32,}"),
    ),
    # GitHub tokens: ghp_ gho_ ghu_ ghs_ ghr_ plus 36 alphanumerics, and the
    # fine-grained github_pat_ plus 22 or more.
    (
        "github-token",
        re.compile(
            r"(?<![A-Za-z0-9])(?:gh[pousr]_[A-Za-z0-9]{36}(?![A-Za-z0-9])"
            r"|github_pat_[A-Za-z0-9_]{22,})"
        ),
    ),
    # Slack tokens: xox{b,a,p,r,s}- plus 10 or more token characters.
    (
        "slack-token",
        re.compile(r"(?<![A-Za-z0-9])xox[baprs]-[A-Za-z0-9-]{10,}"),
    ),
    # Google API key: AIza plus exactly 35 of [0-9A-Za-z_-].
    (
        "google-api-key",
        re.compile(r"(?<![A-Za-z0-9])AIza[0-9A-Za-z_-]{35}(?![0-9A-Za-z_-])"),
    ),
    # PEM private-key armour header, with or without algorithm words (RSA, EC,
    # OPENSSH, ENCRYPTED, ...). A certificate header is not a private key.
    (
        "pem-private-key",
        re.compile(r"-{5}BEGIN (?:[A-Z]+ )*PRIVATE KEY-{5}"),
    ),
    # z.ai-style key: 32 hex characters, a dot, 16 alphanumerics.
    (
        "zai-key",
        re.compile(
            r"(?<![A-Za-z0-9])[0-9a-f]{32}\.[A-Za-z0-9]{16}(?![A-Za-z0-9])"
        ),
    ),
    # JWT: three base64url segments, the first two starting eyJ (a base64url
    # encoded JSON object opening brace and quote).
    (
        "jwt-token",
        re.compile(
            r"(?<![A-Za-z0-9_-])eyJ[A-Za-z0-9_-]+\.eyJ[A-Za-z0-9_-]+\.[A-Za-z0-9_-]+"
        ),
    ),
]

PREFIX_LEN = 6
SKIP_FILES = {"Cargo.lock"}


def finish(status, lines, code):
    print(f"STATUS: {status}")
    for line in lines:
        print(line)
    sys.exit(code)


def tracked_files():
    try:
        subprocess.run(
            ["git", "-C", root, "rev-parse", "--is-inside-work-tree"],
            check=True,
            capture_output=True,
        )
        listing = subprocess.run(
            ["git", "-C", root, "ls-files", "-z"],
            check=True,
            capture_output=True,
        ).stdout
    except (OSError, subprocess.CalledProcessError):
        finish(
            "GIT_MISSING",
            [
                f"GIT_MISSING: git is unavailable or {root} is not a git work tree",
                "FAIL: 0 file(s) scanned (GIT_MISSING); a gate that reads nothing proves nothing",
            ],
            2,
        )
    return [p for p in listing.decode("utf-8", "surrogateescape").split("\0") if p]


def prefix(value):
    return value[:PREFIX_LEN] + "..."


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
                    f"FAIL: ALLOW_MALFORMED: {allowlist_path}:{number}: "
                    "want '<path>|<literal>|<reason>'"
                )
                continue
            if not parts[2].strip():
                problems.append(
                    f"FAIL: ALLOW_NO_REASON: {allowlist_path}:{number}: entry for "
                    f"'{parts[0].strip()}' ({prefix(parts[1])}) carries no reason"
                )
                continue
            entries.append(
                {
                    "path": parts[0].strip(),
                    "literal": parts[1],
                    "line": number,
                    "used": 0,
                }
            )
    return entries, problems


def relpath_of_allowlist():
    try:
        rel = os.path.relpath(os.path.realpath(allowlist_path), os.path.realpath(root))
    except ValueError:
        return None
    rel = rel.replace(os.sep, "/")
    return None if rel.startswith("..") else rel


files = tracked_files()
if not files:
    finish(
        "NO_TRACKED_FILES",
        [
            f"NO_TRACKED_FILES: git ls-files lists nothing under {root}",
            "FAIL: 0 file(s) scanned (NO_TRACKED_FILES); a gate that reads nothing proves nothing",
        ],
        2,
    )

entries, problems = load_allowlist()
allowlist_rel = relpath_of_allowlist()

scanned = 0
allowlisted = 0
hits = []
for name in files:
    if os.path.basename(name) in SKIP_FILES:
        continue
    full = os.path.join(root, name)
    if os.path.islink(full) or not os.path.isfile(full):
        continue
    try:
        with open(full, encoding="utf-8") as fh:
            text = fh.read()
    except (OSError, UnicodeDecodeError):
        continue
    scanned += 1

    own_literals = set()
    if name == allowlist_rel:
        for raw in text.splitlines():
            parts = raw.split("|", 2)
            if len(parts) == 3 and not raw.lstrip().startswith("#") and parts[1]:
                own_literals.add(parts[1])

    for shape, rx in SHAPES:
        for match in rx.finditer(text):
            value = match.group(0)
            line_no = text.count("\n", 0, match.start()) + 1
            if name == allowlist_rel:
                line_text = text.splitlines()[line_no - 1]
                fields = line_text.split("|", 2)
                if (
                    len(fields) == 3
                    and not line_text.lstrip().startswith("#")
                    and fields[1] == value
                    and value in own_literals
                ):
                    continue
            exempt = [e for e in entries if e["path"] == name and e["literal"] == value]
            if exempt:
                for entry in exempt:
                    entry["used"] += 1
                allowlisted += 1
                continue
            hits.append((name, line_no, shape, value))

stale = [e for e in entries if e["used"] == 0]
out = []
for name, line_no, shape, value in hits:
    out.append(f"FAIL: KEY_SHAPE: {name}:{line_no}: {shape} ({prefix(value)})")
out.extend(problems)
for entry in stale:
    out.append(
        f"FAIL: STALE_ALLOW: {allowlist_path}:{entry['line']}: entry for "
        f"'{entry['path']}' ({prefix(entry['literal'])}) exempts no key shape"
    )

if hits or problems or stale:
    extra = ""
    if stale:
        extra += f"; {len(stale)} STALE_ALLOW entr{'y' if len(stale) == 1 else 'ies'}"
    if problems:
        extra += f"; {len(problems)} bad allowlist line(s)"
    out.append(
        f"FAIL: {len(hits)} credential key shape(s) in "
        f"{len({h[0] for h in hits})} file(s){extra}"
    )
    finish("FAIL", out, 1)

out.append(
    f"OK: {scanned} file(s) scanned, 0 credential key shape(s) "
    f"(allowlisted: {allowlisted})"
)
finish("OK", out, 0)
PY

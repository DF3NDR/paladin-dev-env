#!/usr/bin/env bash
# check-version-strings.sh
#
# Offline, check-only gate that holds every copyable version string in the
# user-facing material to the workspace version (Phase 54, FIRST-03,
# D-06..D-12). A reader who pastes `paladin-ai = "0.5"` from the docs into a
# fresh crate gets a different crate than the one the docs describe; this gate
# turns that drift into a red `make check-gates` and a red required CI job
# instead of a one-off sweep that rots.
#
# The wanted version is the root Cargo.toml [package].version, read with
# tomllib (falling back to [workspace.package].version when the package
# inherits it). The workspace package names are the [package].name of the root
# and of every crates/*/Cargo.toml. Equality is exact string equality on the
# version token: there is no semver normalisation, so `1.2.3` differs from
# `1.2.30`, from `1.2` and from `1.2.3-rc.1`.
#
# Scanned set (every file read as UTF-8; a file that is not valid UTF-8 is
# skipped, never a crash): the root README.md, every crates/*/README.md, every
# file under docs/src and k8s/, and crates/paladin-web/openapi.json.
#
# Pattern classes:
#   1. Cargo pins whose key, or `package =` value, is a workspace package name:
#        name = "X"
#        name = { version = "X", ... }       (including an inline table whose
#                                              closing brace is on a later line)
#        alias = { package = "<ws>", version = "X" }
#      matched inside code fences and `//!` lines too.
#   2. `Current version: X` lines (markdown emphasis and backticks around the
#      token are stripped, then one trailing `.`).
#   3. Under k8s/ only: `version:` labels (an optional leading `v` is accepted;
#      `apiVersion:` is never a label) and the `image:` tags of `paladin-server`
#      and `paladin` (a tag that starts with an optional `v`, digits, a dot and
#      digits; compared exactly, so `paladin-server:v1.2.3` is reported).
#   4. `info.version` of crates/paladin-web/openapi.json.
#
# Two Cargo shapes are deliberately NOT matched (neither exists in the tree; the
# harness pins each choice): a `[dependencies.<name>]` table with `version =`
# on a later line, and a `version =` placed after a multi-line value inside an
# inline table. An inline table is read from its opening brace to the first
# closing brace or the end of that line.
#
# MSRV literal classes (Phase 59, GATE-09). The MSRV is
# [workspace.package].rust-version in the root Cargo.toml, read with tomllib; a
# missing, empty or non-`major.minor` value is the named failure
# MSRV_SOURCE_MISSING. Versions compare numerically on (major, minor), so
# `1.100` is above `1.94` and `1.88.0` agrees with `1.88`.
#   5. MSRV phrases (equality): an explicit list of anchored phrase patterns
#      (README badge `rust-<v>%2B`, `Rust >= <v>` / `Rust ≥ <v>`, `Rust <v> or
#      later`, `Install Rust <v>+`, `MSRV <v>`, `MSRV (Rust <v>)`, `Current MSRV:
#      Rust <v>`, ...) scanned over README.md, examples/README.md and every
#      docs/src/**/*.md. Each captured `major.minor` token is bounded so a longer
#      dotted or digit run is never read as a claim. A value that differs from the
#      MSRV is `MSRV_MISMATCH: <path>:<line>: <class> states <v>, workspace
#      rust-version is <msrv>`. These are NOT MSRV claims and are deliberately
#      outside the phrase list: `rustc 1.88.0 (...)` tool-output transcripts,
#      `Rust 1.95 compiler improvements`, devcontainer prose, `VS Code 1.85+`,
#      and dependency pins such as `async-trait = "0.1.88"`.
#   6. MSRV manifest literals (equality): the `[package].rust-version` of the root
#      and of every crates/*/Cargo.toml, parsed structurally. A string must equal
#      the MSRV; `rust-version.workspace = true` is an agreeing site; a manifest
#      with no `rust-version` (crates/doc-examples) is not a site.
#   7. MSRV CI job (equality): .github/workflows/ci.yml is loaded with the YAML
#      loader scripts/check-workflow-triggers.sh uses (PyYAML; comments are never
#      matched) and only job id `msrv` is read: its `name` (`Rust <v>`),
#      `env.RUSTUP_TOOLCHAIN`, every step `name` containing `Rust <v>`, every
#      `uses: dtolnay/rust-toolchain@<ref>` and any `with.key` of the form
#      `msrv-<v>`. The job's own rename is Phase 63's, not this gate's.
#   8. Toolchain floor (at least the MSRV): every `FROM rust:<v>[-...]` in
#      Dockerfile* and .devcontainer/Dockerfile*, and `channel` in
#      rust-toolchain.toml. A tag with no `major.minor` (`rust:slim`, `rust:1-slim`,
#      `channel = "stable"`) is not a site. A value below the MSRV is
#      `MSRV_BELOW_FLOOR: <path>:<line>: <v> is below rust-version <msrv>`: an
#      image that cannot build the workspace once the MSRV is raised.
#
# Never vacuous: besides MISMATCH and OK there are five named failures.
# NO_VERSION (the root Cargo.toml carries no version string), MSRV_SOURCE_MISSING
# (no usable workspace rust-version), STALE_EXEMPTION (an EXEMPT path is not a
# file), ZERO_FILES (the scan set is empty) and CLASS_UNMATCHED (a class matched
# nothing anywhere, so a rotted pattern cannot make the gate pass). The status
# line is the first applicable of them in that order, then MISMATCH, then the
# first MSRV finding kind, then OK; every finding and every named failure is
# listed before exit, so nothing is hidden behind the first.
#
# EXEMPT (per file, with one reason each, D-08): the in-script EXEMPT list holds
# exactly one file, the historical migration guide. A stale pin there passes;
# identical content in any other scanned file fails.
#
# Offline: no network, no cargo; python3 with tomllib only. Check-only: this
# script never writes to, rewrites or reformats a file it scans, and it has no
# option parsing and no write mode (D-12). To fix a finding, edit the string to
# the workspace version yourself.
#
# Test-only seam: VERSION_STRINGS_ROOT relocates every input (Cargo.toml, the
# manifests, the scanned files and the EXEMPT lookup, whose paths are
# root-relative) to a fixture tree. CI and the Makefile target set no
# environment, so the default is the repository root.
#
# Usage:  ./scripts/check-version-strings.sh
# Exit:   0 when every matched string equals the workspace version, 1 otherwise.

set -euo pipefail

WORKSPACE_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
ROOT="${VERSION_STRINGS_ROOT:-${WORKSPACE_ROOT}}"

if ! command -v python3 >/dev/null 2>&1; then
    echo "ERROR: python3 is required for Cargo.toml parsing." >&2
    exit 1
fi

echo "🔍 Checking copyable version strings against the workspace version ..."

REPORT=$(python3 - "${ROOT}" <<'PY'
import glob
import json
import os
import re
import sys
import tomllib

root = sys.argv[1]

# Files exempt from every class, each with the reason it is exempt (D-08).
# Add an entry only with a reason; review any new entry.
EXEMPT = {
    "docs/src/api-reference/migration-guide.md":
        "historical 0.4 upgrade rows; the guide stops at v0.5.0 (FIRST-02)",
}

OPENAPI = "crates/paladin-web/openapi.json"

CLASS_NAMES = {
    1: "Cargo pins",
    2: "Current version lines",
    3: "k8s labels and image tags",
    4: "openapi.json info.version",
    5: "MSRV phrases",
    6: "MSRV manifest literals",
    7: "MSRV CI msrv job",
    8: "MSRV toolchain floor",
}
MSRV_CLASSES = (5, 6, 7, 8)  # not evaluated when the MSRV source is missing


def rel(path):
    return os.path.relpath(path, root).replace(os.sep, "/")


def load_manifest(path):
    try:
        with open(path, "rb") as fh:
            return tomllib.load(fh)
    except (OSError, tomllib.TOMLDecodeError):
        return None


# --- The wanted version and the workspace package names. ---
root_manifest = load_manifest(os.path.join(root, "Cargo.toml"))
want = None
names = set()
if root_manifest is not None:
    package = root_manifest.get("package", {})
    want = package.get("version")
    if not isinstance(want, str):
        # `version.workspace = true` inherits from [workspace.package].
        want = root_manifest.get("workspace", {}).get("package", {}).get("version")
    if not isinstance(want, str):
        want = None
    if isinstance(package.get("name"), str):
        names.add(package["name"])
for manifest_path in sorted(glob.glob(os.path.join(root, "crates", "*", "Cargo.toml"))):
    manifest = load_manifest(manifest_path)
    if manifest is None:
        continue
    name = manifest.get("package", {}).get("name")
    if isinstance(name, str):
        names.add(name)

# --- The MSRV (GATE-09): [workspace.package].rust-version. ---
def major_minor(text):
    """(major, minor) of `1.88` / `1.88.0` / `1.100`, or None when it is not a version."""
    match = re.fullmatch(r"(\d+)\.(\d+)(?:\.\d+)?", text.strip())
    return (int(match.group(1)), int(match.group(2))) if match else None


msrv = None
if root_manifest is not None:
    candidate = root_manifest.get("workspace", {}).get("package", {}).get("rust-version")
    if isinstance(candidate, str) and major_minor(candidate) is not None:
        msrv = candidate.strip()
msrv_key = major_minor(msrv) if msrv is not None else None

# --- The scan set: sorted, deterministic, minus EXEMPT. ---
scan = []
if os.path.isfile(os.path.join(root, "README.md")):
    scan.append("README.md")
scan += sorted(rel(p) for p in glob.glob(os.path.join(root, "crates", "*", "README.md")))
for top in ("docs/src", "k8s"):
    for dirpath, dirnames, filenames in os.walk(os.path.join(root, top)):
        dirnames.sort()
        for filename in sorted(filenames):
            scan.append(rel(os.path.join(dirpath, filename)))
if os.path.isfile(os.path.join(root, OPENAPI)):
    scan.append(OPENAPI)
scan = sorted(set(scan) - set(EXEMPT))

texts = {}
for path in scan:
    try:
        with open(os.path.join(root, path), "r", encoding="utf-8") as fh:
            texts[path] = fh.read()
    except (UnicodeDecodeError, OSError):
        continue  # not valid UTF-8 (or unreadable): skipped, never a crash

findings = []  # (path, line, found)
msrv_findings = []  # (kind, path, line, detail)
counts = {n: 0 for n in CLASS_NAMES}


def record(klass, path, lineno, found):
    """Count one candidate string; report it when it is not the workspace version."""
    counts[klass] += 1
    if want is not None and found != want:
        findings.append((path, lineno, found))


# --- Class 1: Cargo pins. ---
# A key (no word or `-` character before it), `=`, then a quoted string or `{`
# and the rest of the line up to the first `}` (or the end of the line).
PIN_RE = re.compile(
    r'(?<![\w\-])([A-Za-z0-9_][A-Za-z0-9_\-]*)\s*=\s*'
    r'(?:"([^"\n]*)"|\{(.*?)(?:\}|$))'
)
PACKAGE_RE = re.compile(r'(?<![\w\-])package\s*=\s*"([^"]*)"')
VERSION_RE = re.compile(r'(?<![\w\-])version\s*=\s*"([^"]*)"')

# --- Class 2: `Current version: **X**.` lines. ---
CURRENT_RE = re.compile(r'Current version:\s*[*`_]*v?([^*`_\s]+)')

# --- Class 3 (k8s/ only): version labels and first-party image tags. ---
# The first non-blank text must be `version:` / `image:`, so `apiVersion:` and
# prose never match.
LABEL_RE = re.compile(r"""^\s*version:\s*["']?v?([^\s"'#]+)["']?\s*(?:#.*)?$""")
IMAGE_RE = re.compile(
    r"""^\s*(?:-\s+)?image:\s*["']?(?:[\w.\-]+(?::\d+)?/)*"""
    r"""(?:paladin-server|paladin):([^\s"'#]+)"""
)
CANDIDATE_TAG_RE = re.compile(r'^v?\d+\.\d+')

for path in sorted(texts):
    if path == OPENAPI:
        continue
    in_k8s = path.startswith("k8s/")
    for lineno, line in enumerate(texts[path].splitlines(), start=1):
        for match in PIN_RE.finditer(line):
            key, bare, table = match.group(1), match.group(2), match.group(3)
            found = None
            if bare is not None:
                if key in names:
                    found = bare
            else:
                package_match = PACKAGE_RE.search(table)
                target = package_match.group(1) if package_match else key
                if target in names:
                    version_match = VERSION_RE.search(table)
                    if version_match:
                        found = version_match.group(1)
            if found is not None:
                record(1, path, lineno, found)
        for match in CURRENT_RE.finditer(line):
            token = match.group(1)
            if token.endswith("."):
                token = token[:-1]
            record(2, path, lineno, token)
        if in_k8s:
            label = LABEL_RE.match(line)
            if label:
                record(3, path, lineno, label.group(1))
            image = IMAGE_RE.match(line)
            if image and CANDIDATE_TAG_RE.match(image.group(1)):
                record(3, path, lineno, image.group(1))

# --- Class 4: openapi.json info.version. ---
if OPENAPI in texts:
    openapi_lines = texts[OPENAPI].splitlines()
    try:
        info_version = json.loads(texts[OPENAPI]).get("info", {}).get("version")
    except (ValueError, AttributeError):
        info_version = None
    if not isinstance(info_version, str):
        info_version = "<missing>"
    # Report the first line at or after the one holding "info" that names "version".
    info_at = next((i for i, text in enumerate(openapi_lines) if '"info"' in text), 0)
    version_at = next(
        (i for i in range(info_at, len(openapi_lines)) if '"version"' in openapi_lines[i]),
        info_at,
    )
    counts[4] += 1
    if want is not None and info_version != want:
        findings.append((OPENAPI, version_at + 1, info_version))

# --- Class 5: MSRV phrases. ---
# `V` captures one `major.minor` token that is not part of a longer dotted or
# digit run (`1.88.0`, `0.1.88` and `1.880` are not `1.88`); a trailing sentence
# period is fine. `V0` is the same token followed by an explicit `.0` patch.
V = r"(?<![\d.])(\d+\.\d+)(?!\d|\.\d)"
V0 = r"(?<![\d.])(\d+\.\d+)\.0(?!\d|\.\d)"
MSRV_PHRASES = [
    ("MSRV badge", re.compile(r"(?<![A-Za-z])rust-" + V + r"%2B")),
    ("Rust >= phrase", re.compile(r"Rust\s*(?:≥|>=)\s*" + V)),
    ("Rust or later phrase", re.compile(r"Rust " + V + r" or later")),
    ("Install Rust phrase", re.compile(r"Install Rust " + V + r"\+")),
    ("MSRV phrase", re.compile(r"MSRV " + V)),
    ("MSRV (Rust) phrase", re.compile(r"MSRV \(Rust " + V + r"\)")),
    ("Current MSRV phrase",
     re.compile(r"Current MSRV(?:\*\*)?:\s*(?:\*\*)?Rust " + V)),
    ("Rust requirement bullet", re.compile(r"\*\*Rust\*\*:\s*" + V + r" or later")),
    ("Rust Version bullet", re.compile(r"\*\*Rust Version\*\*:\s*" + V + r"\+")),
    ("Rust requirement table row",
     re.compile(r"\|\s*\*\*Rust\*\*\s*\|\s*" + V0 + r"\s*\|")),
    ("rustc version hint", re.compile(r"should print\s*(?:≥|>=)\s*" + V0)),
]


def record_msrv(klass, path, lineno, label, found):
    """Count one MSRV claim; report it when its major.minor is not the MSRV."""
    counts[klass] += 1
    if msrv_key is not None and major_minor(found) != msrv_key:
        msrv_findings.append((
            "MSRV_MISMATCH", path, lineno,
            f"MSRV_MISMATCH: {path}:{lineno}: {label} states {found}, "
            f"workspace rust-version is {msrv}"))


if msrv is not None:
    phrase_set = []
    for fixed in ("README.md", "examples/README.md"):
        if os.path.isfile(os.path.join(root, fixed)):
            phrase_set.append(fixed)
    for dirpath, dirnames, filenames in os.walk(os.path.join(root, "docs", "src")):
        dirnames.sort()
        for filename in sorted(filenames):
            if filename.endswith(".md"):
                phrase_set.append(rel(os.path.join(dirpath, filename)))
    for path in sorted(set(phrase_set) - set(EXEMPT)):
        try:
            with open(os.path.join(root, path), "r", encoding="utf-8") as fh:
                phrase_lines = fh.read().splitlines()
        except (UnicodeDecodeError, OSError):
            continue
        for lineno, line in enumerate(phrase_lines, start=1):
            seen = set()
            for label, pattern in MSRV_PHRASES:
                for match in pattern.finditer(line):
                    if match.start(1) in seen:
                        continue
                    seen.add(match.start(1))
                    record_msrv(5, path, lineno, label, match.group(1))

# --- Class 6: manifest rust-version literals. ---
def table_key_line(path, table, key):
    """1-based line of `key` inside `[table]` of the manifest at `path` (1 if not found)."""
    current = None
    try:
        with open(os.path.join(root, path), "r", encoding="utf-8") as fh:
            lines = fh.read().splitlines()
    except (OSError, UnicodeDecodeError):
        return 1
    for lineno, line in enumerate(lines, start=1):
        header = re.match(r"^\s*\[([^\[\]]+)\]\s*(?:#.*)?$", line)
        if header:
            current = header.group(1).strip()
        elif current == table and re.match(r"^\s*" + re.escape(key) + r"\b", line):
            return lineno
    return 1


if msrv is not None:
    manifest_paths = ["Cargo.toml"] + sorted(
        rel(p) for p in glob.glob(os.path.join(root, "crates", "*", "Cargo.toml")))
    for path in manifest_paths:
        manifest = load_manifest(os.path.join(root, path))
        package_table = manifest.get("package") if manifest is not None else None
        if not isinstance(package_table, dict) or "rust-version" not in package_table:
            continue  # no rust-version: not a site
        value = package_table["rust-version"]
        lineno = table_key_line(path, "package", "rust-version")
        if isinstance(value, dict) and value.get("workspace") is True:
            counts[6] += 1  # inherits the workspace value: an agreeing site
        elif isinstance(value, str):
            record_msrv(6, path, lineno, "manifest rust-version", value)
        else:
            record_msrv(6, path, lineno, "manifest rust-version", repr(value))

# --- Class 7: the ci.yml msrv job. ---
CI_PATH = ".github/workflows/ci.yml"
ci_note = ""
if msrv is not None and os.path.isfile(os.path.join(root, CI_PATH)):
    try:
        import yaml
    except ImportError:
        print("ERROR: PyYAML is required to parse .github/workflows/ci.yml "
              "(the same loader scripts/check-workflow-triggers.sh uses).", file=sys.stderr)
        sys.exit(1)
    try:
        with open(os.path.join(root, CI_PATH), "r", encoding="utf-8") as fh:
            ci_text = fh.read()
        ci_data = yaml.safe_load(ci_text)
    except (OSError, UnicodeDecodeError, yaml.YAMLError) as exc:
        ci_data, ci_text = None, ""
        ci_note = f" ({CI_PATH} did not parse: {exc})"
    ci_lines = ci_text.splitlines()
    job = None
    if isinstance(ci_data, dict) and isinstance(ci_data.get("jobs"), dict):
        job = ci_data["jobs"].get("msrv")
    if isinstance(job, dict):
        job_at = next((i for i, text in enumerate(ci_lines) if re.match(r"^\s*msrv:\s*$", text)), 0)

        def ci_line(needle):
            """1-based line of the first `needle` inside the msrv job (the job header if absent)."""
            return next((i + 1 for i in range(job_at, len(ci_lines)) if needle in ci_lines[i]),
                        job_at + 1)

        RUST_V = re.compile(r"Rust " + V)
        job_name = job.get("name")
        if isinstance(job_name, str) and RUST_V.search(job_name):
            record_msrv(7, CI_PATH, ci_line(job_name), "msrv job name",
                        RUST_V.search(job_name).group(1))
        job_env = job.get("env")
        if isinstance(job_env, dict) and "RUSTUP_TOOLCHAIN" in job_env:
            env_line = ci_line("RUSTUP_TOOLCHAIN")
            raw = re.search(r"RUSTUP_TOOLCHAIN:\s*[\"']?([^\s\"'#]+)", ci_lines[env_line - 1]) \
                if env_line <= len(ci_lines) else None
            record_msrv(7, CI_PATH, env_line, "msrv job RUSTUP_TOOLCHAIN",
                        raw.group(1) if raw else str(job_env["RUSTUP_TOOLCHAIN"]))
        for step in job.get("steps") or []:
            if not isinstance(step, dict):
                continue
            step_name = step.get("name")
            if isinstance(step_name, str) and RUST_V.search(step_name):
                record_msrv(7, CI_PATH, ci_line(step_name), "msrv job step name",
                            RUST_V.search(step_name).group(1))
            uses = step.get("uses")
            if isinstance(uses, str) and uses.startswith("dtolnay/rust-toolchain@"):
                ref = uses.split("@", 1)[1]
                record_msrv(7, CI_PATH, ci_line(uses), "msrv job toolchain pin", ref)
            step_with = step.get("with")
            if isinstance(step_with, dict) and isinstance(step_with.get("key"), str):
                cache_key = re.fullmatch(r"msrv-(.+)", step_with["key"])
                if cache_key:
                    record_msrv(7, CI_PATH, ci_line(step_with["key"]), "msrv job cache key",
                                cache_key.group(1))

# --- Class 8: the toolchain floor (version >= MSRV). ---
FROM_RE = re.compile(r"^\s*FROM\s+(?:--\S+\s+)*rust:(\d+\.\d+)(?:\.\d+)?(?=[-@\s]|$)", re.I)


def record_floor(path, lineno, found):
    """Count one toolchain site; report it when its major.minor is below the MSRV."""
    counts[8] += 1
    if major_minor(found) < msrv_key:
        msrv_findings.append((
            "MSRV_BELOW_FLOOR", path, lineno,
            f"MSRV_BELOW_FLOOR: {path}:{lineno}: {found} is below rust-version {msrv}"))


if msrv is not None:
    image_files = sorted({
        rel(p)
        for pattern in ("Dockerfile*", os.path.join(".devcontainer", "Dockerfile*"))
        for p in glob.glob(os.path.join(root, pattern)) if os.path.isfile(p)})
    for path in image_files:
        try:
            with open(os.path.join(root, path), "r", encoding="utf-8") as fh:
                image_lines = fh.read().splitlines()
        except (UnicodeDecodeError, OSError):
            continue
        for lineno, line in enumerate(image_lines, start=1):
            image = FROM_RE.match(line)
            if image:
                record_floor(path, lineno, image.group(1))
    toolchain = load_manifest(os.path.join(root, "rust-toolchain.toml"))
    channel = toolchain.get("toolchain", {}).get("channel") if toolchain is not None else None
    if isinstance(channel, str) and major_minor(channel) is not None:
        found = ".".join(channel.strip().split(".")[:2])
        record_floor("rust-toolchain.toml", table_key_line("rust-toolchain.toml", "toolchain",
                                                           "channel"), found)

findings.sort(key=lambda f: (f[0], f[1]))
msrv_findings.sort(key=lambda f: (f[1], f[2], f[0]))

# --- Named failures, in status-line priority order. ---
named = []  # (token, detail line)
if want is None:
    named.append(("NO_VERSION",
                  "NO_VERSION: the root Cargo.toml has no [package].version or "
                  "[workspace.package].version string, so there is no version to "
                  "hold the copyable strings to."))
if msrv is None:
    named.append(("MSRV_SOURCE_MISSING",
                  "MSRV_SOURCE_MISSING: the root Cargo.toml has no non-empty "
                  "[workspace.package].rust-version of the form major.minor, so there "
                  "is no MSRV to hold the MSRV literals to."))
for exempt_path in sorted(EXEMPT):
    if not os.path.isfile(os.path.join(root, exempt_path)):
        named.append(("STALE_EXEMPTION",
                      f"STALE_EXEMPTION: {exempt_path} ({EXEMPT[exempt_path]}) names "
                      "a file that does not exist; remove the entry or fix the path."))
if not texts:
    named.append(("ZERO_FILES",
                  f"ZERO_FILES: scanned 0 file(s) under {root}; a broken scan set "
                  "is a named failure, never a pass."))
for klass in sorted(CLASS_NAMES):
    if klass in MSRV_CLASSES and msrv is None:
        continue  # cannot be evaluated; MSRV_SOURCE_MISSING already names the cause
    if counts[klass] == 0:
        named.append(("CLASS_UNMATCHED",
                      f"CLASS_UNMATCHED: class {klass} ({CLASS_NAMES[klass]}) "
                      f"matched nothing in {len(texts)} scanned file(s)"
                      + (ci_note if klass == 7 else "")))

if named or findings or msrv_findings:
    if named:
        print(named[0][0])
    elif findings:
        print("MISMATCH")
    else:
        print(msrv_findings[0][0])
    for _, detail in named:
        print(detail)
    for path, lineno, found in findings:
        print(f"{path}:{lineno}: found '{found}', want '{want}'")
    for _, _, _, detail in msrv_findings:
        print(detail)
    sys.exit(0)

print("OK")
per_class = "; ".join(f"class {n} {CLASS_NAMES[n]}: {counts[n]}" for n in sorted(CLASS_NAMES))
print(f"OK: {len(texts)} file(s) scanned, every copyable version string equals "
      f"'{want}' and every MSRV literal agrees with rust-version '{msrv}' "
      f"({per_class}; exempt files: {len(EXEMPT)})")
sys.exit(0)
PY
)

STATUS_LINE=$(head -n1 <<<"${REPORT}")
DETAIL=$(tail -n +2 <<<"${REPORT}")

if [ "${STATUS_LINE}" = "OK" ]; then
    echo "✅ ${DETAIL}"
    exit 0
else
    echo "❌ Version-string check failed (${STATUS_LINE})"
    echo ""
    echo "${DETAIL}"
    echo ""
    echo "If this failure is unexpected:"
    echo "  1. Edit each reported string to the workspace version. This gate never"
    echo "     edits a file; the checklist above is one file:line per finding."
    echo "  2. Exempt a whole file only by adding it to EXEMPT in this script with a"
    echo "     one-line reason (D-08); do not exempt a file to silence a stale pin."
    exit 1
fi

#!/usr/bin/env bash
# check-first-log-line.sh
#
# Offline, read-only, static gate over the startup path of every binary: it
# fails when a log or print macro renders a configuration-bearing value with
# Debug (Phase 59, GATE-08, second half). In v0.11.0 the first line the server
# wrote was `info!("Loaded configuration: {:?}", config);`, which printed every
# API key; it was found by dogfooding, not by a gate (DF-07). This probe is
# static and builds nothing, so it can live in `make check-gates`. The
# boot-the-binary probe (run `paladin` with sentinel credentials and read the
# first log line) is deferred; the behavioural side is covered by the
# `settings_summary_names_no_credential` unit tests in src/main.rs.
#
# Probed targets (relative to the root):
#   src/main.rs            required
#   src/bin/*.rs           the glob must match at least one file
#   src/config/setup.rs    probed when it exists
# A required target that is absent, or a src/bin glob that matches nothing, is
# the named failure PROBE_TARGET_MISSING, never a silent pass: a probe that
# scans nothing proves nothing.
#
# Rule 1, CONFIG_IN_LOG. Every invocation of info! debug! warn! error! trace!
# println! eprintln! is read across lines (balanced delimiters, with comments,
# string literals, raw strings, char literals and lifetimes understood, so a
# log line inside a comment or a string is not a call). An argument is
# "config-bearing" when it is a bare identifier or a field path whose last
# segment is config, settings, cfg, opt or args (a leading & or * is ignored).
# The invocation fails as
#
#   CONFIG_IN_LOG: <path>:<line>: <macro> renders <ident> with Debug
#
# when such an argument is bound to a Debug placeholder ({:?}, {:#?}, {:x?},
# explicit {0:?}, or inline {config:?} / named {c:?}, c = config) or is passed
# with the tracing sigil (`?config`, `field = ?config`). `format!` invocations
# nested in the argument list of one of those macros are checked the same way
# (a `format!` that feeds no log macro on the same statement is not). Anything
# inside a #[cfg(test)] item, or a file holding #![cfg(test)], is ignored.
# An escaped `{{config:?}}` is literal text. Display ({}) of a config, a
# summary function call such as settings_summary(&config), and Debug of any
# other value (an error, an address) are not findings.
#
# Rule 2, CREDENTIAL_FIELD_DERIVED_DEBUG. In config source files (src/config/**/*.rs,
# crates/*/src/**/config*.rs, crates/*/src/**/settings*.rs) a struct (outside
# #[cfg(test)]) with a credential-named field, one matching
# (?i)(api_?key|secret|password|token|bearer|access_key), must not list Debug in a
# #[derive(...)] on that struct, and an `impl ... Debug for <Struct>` must exist in the
# same crate (the root package for src/, crates/<name> otherwise). Otherwise:
#
#   CREDENTIAL_FIELD_DERIVED_DEBUG: <path>:<line>: <Struct>.<field>
#
# Named exclusions, fields that hold a count, a label or an env-var name and so no
# credential: names ending _prefix, _budget, _counter or _tokens, max_tokens, and three
# names measured as the only false positives on the real tree (see CRED_EXCLUDE_NAMES):
# api_keys, bearer_token and auth_token_env.
# Tuple structs have no field names and are not read. The manual redacting Debug
# impls stay the primary control; this rule only makes their absence red.
#
# Output: line 1 is the status token (`STATUS: OK`, `STATUS: FAIL` or
# `STATUS: PROBE_TARGET_MISSING`), then one `FAIL:` line per finding, then a
# summary line. Output carries path, line, macro and identifier, never a value.
#
# Environment: FIRST_LOG_LINE_ROOT (default: the repository root) is a test
# seam used by tests/scripts/check-first-log-line_test.sh.
#
# Usage:  ./scripts/check-first-log-line.sh
# Exit:   0 clean, 1 findings, 2 usage error or PROBE_TARGET_MISSING.

set -euo pipefail

WORKSPACE_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
ROOT="${FIRST_LOG_LINE_ROOT:-${WORKSPACE_ROOT}}"

if [ "$#" -gt 0 ]; then
    echo "ERROR: unknown argument: $1" >&2
    echo "Usage: $0   (seam: FIRST_LOG_LINE_ROOT)" >&2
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
import glob
import os
import re
import sys

ROOT = sys.argv[1]

LOG_MACROS = ("info", "debug", "warn", "error", "trace", "println", "eprintln")
CONFIG_NAMES = ("config", "settings", "cfg", "opt", "args")

MACRO_RE = re.compile(r"(?<![\w])(info|debug|warn|error|trace|println|eprintln|format)\s*!\s*(?=[(\[{])")
CONFIG_EXPR_RE = re.compile(
    r"^(?:[A-Za-z_]\w*\s*\.\s*)*(?:%s)$" % "|".join(CONFIG_NAMES)
)
NAMED_ARG_RE = re.compile(r"^([A-Za-z_]\w*)\s*=(?!=)\s*(.*)$", re.S)
SIGIL_RE = re.compile(
    r"^(?:[A-Za-z_][\w.]*\s*=\s*)?\?\s*(.+)$", re.S
)
CHAR_LIT_RE = re.compile(r"'(?:\\[^']*|[^\\'])'")
RAW_PREFIX_RE = re.compile(r'b?r(#*)"')
CFG_TEST_RE = re.compile(r"#\s*\[\s*cfg\s*\(\s*(?:test|all\s*\(\s*test\b[^\]]*)\)\s*\]")
INNER_CFG_TEST_RE = re.compile(r"\A(?:\s|#!\[[^\]]*\])*#!\[\s*cfg\s*\(\s*test\s*\)\s*\]")


def lex(src):
    """Return (code, strings).

    code: same length as src; comments become spaces, string and char literal
    contents become spaces (delimiters and newlines kept).
    strings: {start_offset_of_literal: (content_start, content_end)}.
    """
    n = len(src)
    out = list(src)
    strings = {}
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
                hashes = m.group(1)
                cs = m.end()
                close = '"' + hashes
                ce = src.find(close, cs)
                if ce < 0:
                    ce = n
                strings[i] = (cs, ce)
                blank(cs, ce)
                i = min(n, ce + len(close))
            else:  # b"..."
                cs = i + 2
                j = cs
                while j < n and src[j] != '"':
                    j += 2 if src[j] == "\\" else 1
                strings[i] = (cs, min(j, n))
                blank(cs, min(j, n))
                i = min(n, j + 1)
        elif c == '"':
            cs = i + 1
            j = cs
            while j < n and src[j] != '"':
                j += 2 if src[j] == "\\" else 1
            strings[i] = (cs, min(j, n))
            blank(cs, min(j, n))
            i = min(n, j + 1)
        elif c == "'":
            m = CHAR_LIT_RE.match(src, i)
            if m:
                blank(i + 1, m.end() - 1)
                i = m.end()
            else:  # a lifetime or label
                i += 1
        else:
            i += 1
    return "".join(out), strings


def match_close(code, open_idx):
    """Index of the delimiter closing the one at open_idx, or -1."""
    pairs = {"(": ")", "[": "]", "{": "}"}
    stack = []
    for k in range(open_idx, len(code)):
        ch = code[k]
        if ch in pairs:
            stack.append(pairs[ch])
        elif ch in ")]}":
            if not stack or stack.pop() != ch:
                return -1
            if not stack:
                return k
    return -1


def split_args(code, a, b):
    """Top-level comma split of code[a:b]; yields (start, end) offsets."""
    spans = []
    depth = 0
    start = a
    for k in range(a, b):
        ch = code[k]
        if ch in "([{":
            depth += 1
        elif ch in ")]}":
            depth -= 1
        elif ch == "," and depth == 0:
            spans.append((start, k))
            start = k + 1
    if code[start:b].strip():
        spans.append((start, b))
    return spans


def strip_span(code, a, b):
    while a < b and code[a].isspace():
        a += 1
    while b > a and code[b - 1].isspace():
        b -= 1
    return a, b


def test_spans(code):
    """Offsets of items guarded by #[cfg(test)] (or all(test, ...))."""
    spans = []
    for m in CFG_TEST_RE.finditer(code):
        k = m.end()
        n = len(code)
        # Skip further attributes, then take the item up to its block or ';'.
        while k < n:
            while k < n and code[k].isspace():
                k += 1
            if code.startswith("#[", k) or code.startswith("#![", k):
                e = match_close(code, code.index("[", k))
                k = n if e < 0 else e + 1
            else:
                break
        depth = 0
        while k < n:
            ch = code[k]
            if ch in "([":
                depth += 1
            elif ch in ")]":
                depth -= 1
            elif ch == "{" and depth == 0:
                e = match_close(code, k)
                spans.append((m.start(), n if e < 0 else e + 1))
                break
            elif ch == ";" and depth == 0:
                spans.append((m.start(), k + 1))
                break
            k += 1
    return spans


def placeholders(fmt):
    """Yield (arg, spec) for each {...} placeholder, skipping {{ and }}."""
    fmt = re.sub(r"\\u\{[0-9a-fA-F_]+\}", "", fmt)
    pos = 0
    out = []
    while pos < len(fmt):
        if fmt.startswith("{{", pos) or fmt.startswith("}}", pos):
            pos += 2
            continue
        if fmt[pos] == "{":
            e = fmt.find("}", pos)
            if e < 0:
                break
            inner = fmt[pos + 1 : e]
            arg, _, spec = inner.partition(":")
            out.append((arg.strip(), spec))
            pos = e + 1
            continue
        pos += 1
    return out


def config_ident(expr):
    """The config-bearing expression text, or None."""
    e = expr.strip()
    while True:
        s = re.sub(r"^(?:&\s*mut\s+|&\s*|\*\s*)", "", e)
        if s == e:
            break
        e = s
    e = re.sub(r"\s+", "", e)
    return e if CONFIG_EXPR_RE.match(e) else None


def check_macro(src, code, strings, name_end_open, macro, enclosing):
    """Findings (rendered ident) for one invocation; nested format! recursed."""
    close = match_close(code, name_end_open)
    if close < 0:
        return []
    found = []
    spans = [strip_span(code, a, b) for a, b in split_args(code, name_end_open + 1, close)]
    spans = [(a, b) for a, b in spans if a < b]

    # tracing sigil: ?config or field = ?config
    for a, b in spans:
        m = SIGIL_RE.match(code[a:b])
        if m:
            ident = config_ident(m.group(1))
            if ident:
                found.append(ident)

    fmt_i = next((i for i, (a, b) in enumerate(spans) if a in strings), None)
    if fmt_i is not None:
        cs, ce = strings[spans[fmt_i][0]]
        fmt = src[cs:ce]
        rest = spans[fmt_i + 1 :]
        positional = []
        named = {}
        for a, b in rest:
            text = code[a:b]
            nm = NAMED_ARG_RE.match(text)
            if nm:
                named[nm.group(1)] = nm.group(2).strip()
            else:
                positional.append(text.strip())
        nxt = 0
        for arg, spec in placeholders(fmt):
            if ".*" in spec:
                nxt += 1
            if arg == "":
                expr = positional[nxt] if nxt < len(positional) else None
                nxt += 1
            elif arg.isdigit():
                idx = int(arg)
                expr = positional[idx] if idx < len(positional) else None
            else:
                expr = named.get(arg, arg)
            if spec.endswith("?") and expr is not None:
                ident = config_ident(expr)
                if ident:
                    found.append(ident)

    # nested format! inside this log macro's arguments
    for m in MACRO_RE.finditer(code, name_end_open + 1, close):
        if m.group(1) != "format":
            continue
        inner_open = m.end()
        found.extend(check_macro(src, code, strings, inner_open, "format", macro))
    return found


CRED_FIELD_RE = re.compile(r"(?i)(api_?key|secret|password|token|bearer|access_key)")
CRED_EXCLUDE_SUFFIXES = ("_prefix", "_budget", "_counter", "_tokens")
# max_tokens is a count. The other three were measured as the only false positives on the
# real tree (Phase 59 plan 59-10): api_keys is a Vec of ApiKeyConfig (whose own Debug impl
# redacts) in AuthConfig and a map of API key NAMES to allowances in AllowanceConfig,
# bearer_token is the nested BearerTokenAuthConfig sub-struct, and auth_token_env names
# an environment variable and is documented as never a literal secret.
CRED_EXCLUDE_NAMES = ("max_tokens", "api_keys", "bearer_token", "auth_token_env")
ATTR_RE = r"#\s*\[(?:[^\[\]]|\[[^\]]*\])*\]"
STRUCT_RE = re.compile(
    r"((?:%s\s*)*)(?:pub(?:\s*\([^)]*\))?\s+)?struct\s+([A-Za-z_]\w*)" % ATTR_RE
)
DERIVE_RE = re.compile(r"\bderive\s*\(([^)]*)\)")
DEBUG_TOKEN_RE = re.compile(r"(?:^|[,\s:])Debug\s*(?:,|$)")
FIELD_RE = re.compile(
    r"^(?:%s\s*)*(?:pub(?:\s*\([^)]*\))?\s+)?([A-Za-z_]\w*)\s*:(?!:)" % ATTR_RE
)
IMPL_DEBUG_RE = re.compile(r"\bimpl\b[^{;]*?\bDebug\s+for\s+(?:\w+::)*(\w+)")


def credential_field(name):
    if not CRED_FIELD_RE.search(name):
        return False
    if name in CRED_EXCLUDE_NAMES or name.endswith(CRED_EXCLUDE_SUFFIXES):
        return False
    return True


def config_source_files():
    """Relative paths in rule 2 scope, sorted."""
    found = set()
    for path in glob.glob(os.path.join(ROOT, "src", "config", "**", "*.rs"), recursive=True):
        found.add(path)
    for pat in ("config*.rs", "settings*.rs"):
        for path in glob.glob(
            os.path.join(ROOT, "crates", "*", "src", "**", pat), recursive=True
        ):
            found.add(path)
    return sorted(
        os.path.relpath(p, ROOT).replace(os.sep, "/") for p in found if os.path.isfile(p)
    )


_CRATE_IMPLS = {}


def crate_dir(rel):
    parts = rel.split("/")
    if len(parts) > 2 and parts[0] == "crates":
        return "/".join(parts[:2])
    return ""  # the root package


def manual_debug_names(crate):
    """Struct names with a manual `impl Debug for` anywhere in the crate."""
    if crate in _CRATE_IMPLS:
        return _CRATE_IMPLS[crate]
    base = os.path.join(ROOT, crate, "src") if crate else os.path.join(ROOT, "src")
    names = set()
    for path in glob.glob(os.path.join(base, "**", "*.rs"), recursive=True):
        if not os.path.isfile(path):
            continue
        with open(path, "r", encoding="utf-8", errors="replace") as fh:
            code, _ = lex(fh.read())
        names.update(m.group(1) for m in IMPL_DEBUG_RE.finditer(code))
    _CRATE_IMPLS[crate] = names
    return names


def derives_debug(attrs):
    for d in DERIVE_RE.finditer(attrs):
        if DEBUG_TOKEN_RE.search(d.group(1)):
            return True
    return False


def struct_fields(code, body_start, body_end):
    """Yield (name, offset) for each named field of a brace struct body."""
    depth = 0
    seg_start = body_start
    k = body_start
    segs = []
    while k < body_end:
        ch = code[k]
        if ch in "([{<":
            depth += 1
        elif ch == ">" and k > 0 and code[k - 1] == "-":
            pass  # the arrow of a fn type, not a closing angle bracket
        elif ch in ")]}>":
            depth -= 1
        elif ch == "," and depth == 0:
            segs.append((seg_start, k))
            seg_start = k + 1
        k += 1
    if code[seg_start:body_end].strip():
        segs.append((seg_start, body_end))
    for a, b in segs:
        text = code[a:b]
        m = FIELD_RE.match(text.lstrip())
        if m:
            lead = len(text) - len(text.lstrip())
            yield m.group(1), a + lead + text.lstrip().index(m.group(1), 0)


def probe_config_file(rel):
    path = os.path.join(ROOT, rel)
    with open(path, "r", encoding="utf-8", errors="replace") as fh:
        src = fh.read()
    code, _ = lex(src)
    if INNER_CFG_TEST_RE.match(code):
        return []
    skip = test_spans(code)
    manual = None
    findings = []
    for m in STRUCT_RE.finditer(code):
        if any(a <= m.start() < b for a, b in skip):
            continue
        attrs, name = m.group(1), m.group(2)
        k = m.end()
        n = len(code)
        # skip generics and a where clause up to the body
        depth = 0
        while k < n:
            ch = code[k]
            if ch == "<":
                depth += 1
            elif ch == ">" and code[k - 1] != "-":
                depth -= 1
            elif ch in "{;(" and depth == 0:
                break
            k += 1
        if k >= n or code[k] != "{":
            continue  # unit or tuple struct: no field names
        end = match_close(code, k)
        if end < 0:
            continue
        for fname, off in struct_fields(code, k + 1, end):
            if not credential_field(fname):
                continue
            if manual is None:
                manual = manual_debug_names(crate_dir(rel))
            if derives_debug(attrs) or name not in manual:
                line = src.count("\n", 0, off) + 1
                findings.append((rel, line, name, fname))
    return findings


def probe_file(rel):
    path = os.path.join(ROOT, rel)
    with open(path, "r", encoding="utf-8", errors="replace") as fh:
        src = fh.read()
    code, strings = lex(src)
    if INNER_CFG_TEST_RE.match(code):
        return []
    skip = test_spans(code)
    findings = []
    seen = set()
    for m in MACRO_RE.finditer(code):
        macro = m.group(1)
        if macro not in LOG_MACROS:
            continue
        if any(a <= m.start() < b for a, b in skip):
            continue
        for ident in check_macro(src, code, strings, m.end(), macro, None):
            line = src.count("\n", 0, m.start()) + 1
            key = (line, macro, ident)
            if key in seen:
                continue
            seen.add(key)
            findings.append((rel, line, macro, ident))
    return findings


def main():
    targets = []
    missing = []

    main_rs = os.path.join(ROOT, "src", "main.rs")
    if os.path.isfile(main_rs):
        targets.append("src/main.rs")
    else:
        missing.append("src/main.rs (required target absent)")

    bins = sorted(glob.glob(os.path.join(ROOT, "src", "bin", "*.rs")))
    bins = [b for b in bins if os.path.isfile(b)]
    if bins:
        targets.extend("src/bin/" + os.path.basename(b) for b in bins)
    else:
        missing.append("src/bin/*.rs (glob matched no file)")

    if os.path.isfile(os.path.join(ROOT, "src", "config", "setup.rs")):
        targets.append("src/config/setup.rs")

    findings = []
    for rel in targets:
        findings.extend(probe_file(rel))

    config_files = config_source_files()
    cred_findings = []
    for rel in config_files:
        cred_findings.extend(probe_config_file(rel))

    if missing:
        status = "PROBE_TARGET_MISSING"
    elif findings or cred_findings:
        status = "FAIL"
    else:
        status = "OK"
    print("STATUS: " + status)
    for m in missing:
        print("FAIL: PROBE_TARGET_MISSING: " + m)
    for rel, line, macro, ident in findings:
        print("FAIL: CONFIG_IN_LOG: %s:%d: %s renders %s with Debug" % (rel, line, macro, ident))
    for rel, line, struct, field in cred_findings:
        print("FAIL: CREDENTIAL_FIELD_DERIVED_DEBUG: %s:%d: %s.%s" % (rel, line, struct, field))
    files = len({f[0] for f in findings} | {f[0] for f in cred_findings})
    if status == "OK":
        print(
            "OK: %d startup file(s) and %d config source file(s) probed, "
            "0 config-rendering log line(s), 0 credential field(s) in derived-Debug types"
            % (len(targets), len(config_files))
        )
        return 0
    print(
        "FAIL: %d config-rendering log line(s), %d credential field(s) in a type without "
        "a manual Debug impl, in %d file(s); %d probe target(s) missing"
        % (len(findings), len(cred_findings), files, len(missing))
    )
    return 2 if missing else 1


sys.exit(main())
PY

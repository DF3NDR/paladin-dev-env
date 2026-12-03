---
phase: 59-owner-decisions-gate-repair
reviewed: 2026-12-03T00:00:00Z
depth: standard
files_reviewed: 28
files_reviewed_list:
  - .cargo/audit.toml
  - .cargo/semver-checks-allowlist.toml
  - .github/rulesets/protect-main-branch.json
  - .github/workflows/ci.yml
  - docs/src/appendix/branch-protection.md
  - docs/src/appendix/release-automation.md
  - docs/src/appendix/release-checklist.md
  - docs/src/deployment/cicd.md
  - scripts/check-advisory-register.sh
  - scripts/check-findings-log.sh
  - scripts/check-first-log-line.sh
  - scripts/check-key-shapes.allowlist
  - scripts/check-key-shapes.sh
  - scripts/check-migration-allowlist.sh
  - scripts/check-semver.sh
  - scripts/check-version-strings.sh
  - scripts/finalize-release-body.sh
  - scripts/release-body-fit.sh
  - tests/scripts/check-advisory-register_test.sh
  - tests/scripts/check-findings-log_test.sh
  - tests/scripts/check-first-log-line_test.sh
  - tests/scripts/check-key-shapes_test.sh
  - tests/scripts/check-migration-allowlist_test.sh
  - tests/scripts/check-semver_test.sh
  - tests/scripts/check-version-strings_test.sh
  - tests/scripts/create-or-reuse-release_test.sh
  - tests/scripts/finalize-release-body_test.sh
  - tests/scripts/release-body-fit_test.sh
findings:
  critical: 0
  warning: 5
  info: 6
  total: 11
status: issues_found
---

# Phase 59: Code Review Report

**Reviewed:** 2026-12-03
**Depth:** standard
**Files Reviewed:** 28
**Status:** issues_found

## Summary

Scope was the Phase 59 changes to the gate scripts, their regression harnesses, the CI wiring and the
documentation of the semver required-context rename. All new and changed gates were run against the real
tree and all nine touched regression harnesses were run; every gate and harness is green. The semver
rename is coherent: the ruleset JSON still holds 46 unique contexts, `Semver Checks` resolves to exactly
one job in `ci.yml`, and no script or workflow still refers to the old job id. The write-failure checks in
`finalize-release-body.sh` and `release-body-fit.sh` are correct (the `&&` inside the command substitution
is the right fix), and `check-advisory-register.sh`'s requirement evaluator (caret and tilde bounds,
prerelease ordering, "every locked version" semantics) behaved correctly on every edge I traced.

No security vulnerability or data-loss defect was found in the changed code. The weaknesses are all
**false-negative gaps in the new GATE-08 / GATE-09 gates**: they pass on today's tree, but I demonstrated
by direct probing that each misses the class of defect it is named for. Because these gates exist to stop
a regression of DF-07 (API keys printed at startup), a gate that reads green while missing the same shape
of defect is the more dangerous failure, so these are WARNING rather than INFO.

## Warnings

### WR-01: `check-first-log-line.sh` probes a startup file that does not exist and skips the one that does

**File:** `scripts/check-first-log-line.sh:549-550` (also the header at lines 14-17 and the CI step comment
in `.github/workflows/ci.yml`)
**Issue:** The probe list names `src/config/setup.rs` ("probed when it exists"). In this repository setup is
a directory, `src/config/setup/{mod.rs,service_runner.rs}`, so the `os.path.isfile` test is always false and
the target is silently dropped. The real run confirms it: `3 startup file(s)` probed (main.rs plus the two
bins). The setup module is where services are wired at startup and it already contains `log::info!` calls
(`service_runner.rs:86-194`), so a `log::info!("{:?}", config)` added there passes Rule 1. The "optional
target" semantics turn a renamed or restructured target into a silent pass, which is the exact failure
shape the script's own PROBE_TARGET_MISSING rule says it exists to prevent.
**Fix:** Probe the directory as well as the file, for example:
```python
setup_files = sorted(glob.glob(os.path.join(ROOT, "src", "config", "setup", "**", "*.rs"), recursive=True))
targets.extend(os.path.relpath(p, ROOT).replace(os.sep, "/") for p in setup_files)
if os.path.isfile(os.path.join(ROOT, "src", "config", "setup.rs")):
    targets.append("src/config/setup.rs")
```
and update the header and CI comment. Consider making "none of the optional targets exist" a named failure.

### WR-02: Rule 1 matches identifier and macro names too narrowly (demonstrated false negatives)

**File:** `scripts/check-first-log-line.sh:95-99` (`LOG_MACROS`, `CONFIG_NAMES`, `MACRO_RE`, `CONFIG_EXPR_RE`)
**Issue:** I ran the probe (via `FIRST_LOG_LINE_ROOT`) over a synthetic `src/main.rs`. Each of these rendered a
whole config with Debug and each was reported **clean**:
- `info!("{:?}", app_config)` and `tracing::info!(?app_settings)`: the last path segment must equal
  `config|settings|cfg|opt|args` exactly, so `app_config`, `llm_config`, `server_settings`, `conf`, `options`
  and similar never match.
- `self.config.clone()` or `config.to_owned()` passed to `{:?}`: any method call or cast defeats the regex.
- `print!`, `eprint!`, `dbg!(&config)`, `panic!("{:?}", config)`, `anyhow::bail!("{:?}", config)` and
  `writeln!(out, "{:?}", config)`: not in `LOG_MACROS`. Only `println!`/`eprintln!` are covered, yet the
  header's rationale (DF-07) is any startup line that prints the config, and `dbg!` is a Debug renderer by
  definition.
- `let s = format!("{:?}", config); info!("{}", s);` (documented as out of scope, but it is the commonest way to
  split the call).
Only the literal names `config`, `settings`, `cfg`, `opt` and `args` were detected. A gate whose positive cases
were chosen from the v0.11.0 incident will not catch the next variation of it.
**Fix:** Match the last path segment by suffix (`(?:^|_)(config|settings|cfg|conf|options?|args)$`, case
insensitive), strip a trailing `.clone()`/`.to_owned()`/`.as_ref()` before testing, and extend `LOG_MACROS` with
`print`, `eprint`, `dbg`, `panic`, `write`, `writeln`, `bail`, `anyhow`, `unreachable`. Add a regression case per
variant to `tests/scripts/check-first-log-line_test.sh`.

### WR-03: Rule 2 scope is selected by filename, so a credential-bearing `#[derive(Debug)]` config passes

**File:** `scripts/check-first-log-line.sh:387-399` (`config_source_files`)
**Issue:** Rule 2 only reads `src/config/**`, `crates/*/src/**/config*.rs` and `crates/*/src/**/settings*.rs`.
`crates/paladin-llm/src/openai/embedding.rs:19-28` is a public, re-exported configuration type with
`pub api_key: String` and `#[derive(Debug, Clone)]` and no manual `Debug` impl, and the gate reports
`0 credential field(s) in derived-Debug types`. That is precisely the DF-07 defect (a `{:?}` of the config
prints the key) and the project's own `security.instructions.md` requires "no config type carrying one is
`Debug`-formatted". The file is simply not named `config*.rs`.
**Fix:** Either scan every `crates/*/src/**/*.rs` and `src/**/*.rs` for structs whose name ends in `Config`,
`Settings` or `Options` (or whose fields match `CRED_FIELD_RE`), or keep the filename scope and add a second
pass over all structs with a credential-named field. Then fix `OpenAIEmbeddingConfig` with the same redacting
manual `Debug` pattern `MinioConfig` and `EmailAdapterConfig` already use.

### WR-04: MSRV phrase classes skip patch-form claims, so a stale `x.y.z` MSRV passes

**File:** `scripts/check-version-strings.sh:307-323` (`V`, `V0`, `MSRV_PHRASES`)
**Issue:** `V` has a negative look-ahead `(?!\d|\.\d)`, so the token in `MSRV 1.70.0`, `Rust >= 1.70.0`,
`Rust 1.70.0 or later` and `Install Rust 1.70.0+` is not captured at all: the phrase is neither accepted nor
reported. I confirmed each of these returns no match while `MSRV 1.70` and `Rust 1.70 or later` do. The
manifest classes treat `1.88.0` as agreeing with `1.88` (`major_minor` accepts a patch), so the design intent is
that patch-form values compare, but the prose classes drop them. The phrase list is also a closed enumeration:
`MSRV: 1.70`, `The MSRV is 1.70`, `Rust 1.70+` and `requires Rust 1.70 or newer` are not matched either. The gate
therefore guarantees only the spellings that exist today; the first doc edit that changes phrasing and the value
together is invisible, and the status line still reads "every MSRV literal agrees".
**Fix:** Capture an optional `(?:\.\d+)?` patch in `V` and compare on `(major, minor)` through `major_minor`,
and add the missing phrase shapes (`MSRV(?: is|:)\s+V`, `Rust V\+`, `Rust V or newer`). A safer backstop is a
sweep that flags any `Rust <v>` / `MSRV <v>` token in the scanned docs that is not claimed by a phrase or an
explicit exemption.

### WR-05: `release-checklist.md` still names the deleted `semver` job and the old 0.11.0 baseline

**File:** `docs/src/appendix/release-checklist.md:73`
**Issue:** Phase 59 edited two nearby lines of this file for the rename, but section 5 still reads "The `semver`
CI job checks all twelve crates ... against the published 0.11.0 baseline". The job id is now `semver-checks`
(`ci.yml`), the display name is `Semver Checks`, and the baseline is 0.11.1. A maintainer following the
checklist looks for a job that no longer exists and verifies against the wrong baseline. The README/doc
version-string gate does not catch it because the sentence carries no copyable version phrase.
**Fix:** "The `semver-checks` CI job (`Semver Checks`) checks all twelve crates, `paladin-eval` included, against
the published `SEMVER_BASELINE_VERSION` baseline (see `scripts/check-semver.sh`)".

## Info

### IN-01: Stale explanatory comment in `check-semver.sh` after the re-pin

**File:** `scripts/check-semver.sh:17-23`
**Issue:** The "Why --release-type patch is fixed by flag" paragraph still says "With every manifest at 0.11.0
(equal to the baseline) ... The moment a manifest moves to 0.11.1 or 0.12.0, 0.x inference reads that as a
major-equivalent change". Manifests are now at 0.11.1 and the baseline is 0.11.1, so the paragraph describes a
state that no longer exists and the "moves to 0.11.1" trigger has already happened.
**Fix:** Reword to "With every manifest equal to the baseline the tool infers a patch change today; the moment a
manifest moves past it (for example 0.12.0), 0.x inference reads that as major-equivalent ...".

### IN-02: Baseline literal is repeated in comments and docs despite the "one source" claim

**File:** `scripts/check-semver.sh:8-12`, `docs/src/deployment/cicd.md:65`
**Issue:** The phase's stated outcome is that a re-pin is "a one-line edit" to `SEMVER_BASELINE_VERSION`. The
script header carries two further `0.11.1` literals and `cicd.md` carries `(0.11.1)`. They are comments or prose,
so nothing breaks, but the next re-pin will leave them wrong exactly as WR-05 and IN-01 show happened this time.
**Fix:** Refer to `SEMVER_BASELINE_VERSION` by name in the header and `cicd.md`, or extend
`check-version-strings.sh` with a class that ties them to the script's constant.

### IN-03: `check-key-shapes.sh` prints 6 characters of a hex key

**File:** `scripts/check-key-shapes.sh:155`, `:190-191` (`PREFIX_LEN`, `prefix`)
**Issue:** The output contract is "NEVER the full value" and a 6-character prefix is safe for shapes with a fixed
leading marker (`sk-ant`, `AKIAIO`, `eyJhbG`). For `zai-key` the first 6 characters are 6 of the 32 secret hex
characters, written into CI logs and `STALE_ALLOW` lines. Low risk (24 bits of a 128-bit id), but it contradicts
the T-59-24 stance that a log is a place a credential must not land.
**Fix:** Print the shape name and a prefix only up to the end of the known fixed marker (store a per-shape
`marker_len`), or print no value characters for `zai-key`.

### IN-04: `check-key-shapes.sh` mixes two line-numbering schemes for the allowlist file

**File:** `scripts/check-key-shapes.sh:276-277`
**Issue:** `line_no` is computed with `text.count("\n", ...)`, then used to index `text.splitlines()`.
`str.splitlines` also splits on `\x0b`, `\x0c`, `\x1c-\x1e`, `\x85` and ` /9`, so a stray form feed in the
allowlist file shifts the index and a legitimate own-line literal is reported as a KEY_SHAPE failure (false
positive, fail-closed). Unlikely in practice.
**Fix:** Use `text.split("\n")[line_no - 1]`.

### IN-05: Placeholder stoplist in `check-findings-log.sh` is weaker than documented

**File:** `scripts/check-findings-log.sh:112`, `:255`
**Issue:** `"-"` in `POINTER_STOPLIST` is dead: `POINTER_STRIP` already removes dashes, so the empty case is
reported as NO_POINTER before the stoplist runs. The stoplist matches only the whole pointer, so
`in v0.11.1 — TBD (see later)` or `in v0.11.1 — none yet` is accepted as evidence. Entry headings are matched
case-sensitively, so `### df-12 — x` is neither an entry nor a BAD_HEADING and is dropped silently.
**Fix:** Test the first word of the pointer against the stoplist, drop the `"-"` member, and make the BAD_HEADING
test case-insensitive (`re.match(r"^### df-", line, re.I)`).

### IN-06: Key-shape table omits credential families the project uses

**File:** `scripts/check-key-shapes.sh:100-150` (`SHAPES`)
**Issue:** No shape covers OpenRouter-style `sk-or-v1-<hex>` (the dash after `sk-or` defeats `generic-sk-key`),
`sk-svcacct-` OpenAI service keys, Stripe-style `sk_live_`, or an S3/MinIO secret access key (40 base64
characters, which the repository's own MinIO and S3 adapters take). A committed value of those kinds passes
GATE-08.
**Fix:** Add the dash-segmented `sk-[a-z]+-[A-Za-z0-9_-]{20,}` family, and consider a keyword-anchored rule
(`secret_?key\s*[=:]\s*"[A-Za-z0-9/+]{40}"`) for the S3 secret; keep the allowlist for the documented placeholders.

---

_Reviewed: 2026-12-03_
_Reviewer: Claude (gsd-code-reviewer)_
_Depth: standard_

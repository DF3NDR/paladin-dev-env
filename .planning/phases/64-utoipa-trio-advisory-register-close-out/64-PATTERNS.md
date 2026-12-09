# Phase 64: utoipa Trio & Advisory Register Close-Out - Pattern Map

**Mapped:** 2026-12-08
**Files analyzed:** 17 (6 modified config/governance, 3 modified manifest/lock/spec, 1 modified source, 2 modified docs, 1 ADR amendment, 4 new evidence files)
**Analogs found:** 17 / 17 (no Rust role is new; every file is a modify-in-place or has a Phase 62/63 evidence analog)

## File Classification

| New/Modified File | Role | Data Flow | Closest Analog | Match Quality |
|-------------------|------|-----------|----------------|---------------|
| `crates/paladin-web/Cargo.toml` (lines 38, 39, 44) | config | batch (dependency pin) | itself; Phase 63 sqlx manifest edit (`63-03`, commit `5484bfc`) | exact |
| `Cargo.lock` | config | batch | Phase 63 lock move (`5484bfc`) | exact |
| `crates/paladin-web/openapi.json` | generated artefact | transform (derive to JSON) | `make openapi` regeneration path | exact |
| `SECURITY-EXCEPTIONS.md` (delete 6 `zip` rows, rewrite `paste`, `chrono-tz` rows, preamble prose) | governance record | CRUD on TOML rows | `RUSTSEC-2024-0436` / `-2026-0543` / `-2026-0555` rows (lines 343-401); Phase 60/63 row deletions (`311de5b`, `5484bfc`) | exact |
| `.cargo/audit.toml` | config (mechanical mirror) | batch | itself (`ignore` array lines 51-62) | exact |
| `deny.toml` (`[advisories]` lines 118-142) | config (mechanical mirror) | batch | itself | exact |
| `.cargo/audit.toml` `[output]` gate and `deny.toml` `unsound = "all"` (D-13) | config | batch | no existing `[output]` table; RESEARCH Pattern 3 is the template | no analog (research-sourced) |
| `crates/paladin-storage/src/cron.rs` (DST pin tests, plan 64-01) | test (inline `#[cfg(test)]`) | transform | existing `cron::tests` module lines 156-236 | exact |
| `crates/paladin-storage/src/cron.rs` (spike edit, only if D-09 passes) | utility | transform | itself lines 26-154 | exact |
| `MIGRATION.md` 12.2 (OpenApiRouter, OpenApi rows), 12.3 bullet, 12.8 checklist | docs | CRUD on table rows | 12.2 `from_pool` rows (lines 47-48), `server_capabilities` row (line 32), 12.3 sqlx bullet (line 56), 12.8 item 10 (line 91) | exact |
| `CHANGELOG.md` `[Unreleased]` | docs | append | Phase 63 entry | exact |
| `.planning/decisions/0065-chrono-chrono-tz-disposition.md` (dated amendment) | docs (ADR) | append | other ADR amendment notes (dated-note style in `SECURITY-EXCEPTIONS.md`, e.g. "Re-dated 2026-12-02") | role-match |
| `64-SPEC-DIFF.md` | evidence | doc | `62-SEMVER-MEASUREMENT.md` (header, tree, per-item results) | exact |
| `64-NEGATIVE-RUNS.md` | evidence | doc | `63-NEGATIVE-RUNS.md` (sweep table, then one `### Run (x)` section per run) | exact |
| `64-CLOSEOUT` / CI-style evidence (D-17, D-18 tables, owner alert checklist) | evidence | doc | `63-CI-EVIDENCE.md` (Status table, owner-confirmation paragraph) | exact |
| `64-compare-spec.py` (one-off D-04 script, in phase dir, not `scripts/`) | utility | transform | scratchpad `evidence/cmp_spec.py` (RESEARCH Pattern 2 / Code Examples) | exact (research-sourced) |
| `.planning/todos/pending/2026-11-18-...md`, `2026-11-05-...md` | docs | move to done | existing todo closure convention | role-match |

## Pattern Assignments

### `crates/paladin-web/Cargo.toml`, `Cargo.lock`, `openapi.json` (D-05 single commit)

**Analog:** Phase 63 commit `5484bfc` (manifest + lock + register-row retirement in one commit).

**Manifest edit** (RESEARCH Findings 1; lines 38, 39, 44):
```toml
utoipa = { version = "6", features = ["axum_extras", "chrono", "uuid"] }
utoipa-axum = "0.3"
utoipa-swagger-ui = { version = "10", features = ["axum", "vendored"] }
```

**Lock and spec commands** (RESEARCH Installation):
```bash
cargo update -p utoipa -p utoipa-axum -p utoipa-swagger-ui
UPDATE_OPENAPI=1 cargo test -p paladin-web --lib openapi_matches_committed_baseline -- --quiet   # = make openapi
```
Gotchas: no Rust edits expected; read `git diff Cargo.lock` before committing (cosmetic `windows-sys` edge changes). Frozen golden `crates/paladin-web/tests/fixtures/openapi-v0.9.0.json` must stay byte-identical (`git diff --exit-code <base> -- <path>`). Save the pre-regeneration `openapi.json` to the phase dir first so the D-04 script has a "before" file. A non-empty D-04 difference is a blocking checkpoint (D-02).

---

### `SECURITY-EXCEPTIONS.md`, `.cargo/audit.toml`, `deny.toml` (register edits)

**Analog:** the existing rows themselves. All three files must change in the same commit as the lock move (59 D-12; guard clause 4 `CLAUSE4_PATCHED` fails otherwise).

**Row schema to copy** (`SECURITY-EXCEPTIONS.md` lines 343-356, the `paste` row, 13 fields):
```toml
[[exception]]
id = "RUSTSEC-2024-0436"
class = "unmaintained"
crate = "paste"
path = "paste 1.0.15 (proc-macro) -> utoipa-axum 0.2.0 -> paladin-web (OpenAPI route registration)"
why_present = "..."
why_not_fixable = "..."
owner = "DF3NDR"
review_date = "2027-03-01"
scope = "..."
compensating_control = "..."
revisit_condition = "..."
patched = []
unaffected = []
```

**Edits by row:**
- Delete six `zip` rows: RUSTSEC-2026-0367, -0368, -0369, -0429 (around line 179 onward) and -0545 (line 239), -0548 (around line 255). Delete the matching six ignore lines in `deny.toml` lines 125-130 and the six ids in `.cargo/audit.toml` lines 56-61 (keep `RUSTSEC-2025-0111`, `-0187`, `-0194`, `-0195`). Also delete the `zip` comment blocks in `.cargo/audit.toml` lines 36-49. Expected guard output after: `13 register row(s) checked against 13 deny.toml and 4 .cargo/audit.toml ignore entries`.
- Rewrite `paste` row (lines 343-356, `deny.toml` line 137): the row stays (still locked via `tokenizers 0.23.2` via `fastembed 7.1.0`, optional `paladin-llm` `local-embeddings`). Change `path`, `why_present`, `why_not_fixable`, `scope`, `review_date` (2027-03-01) and `revisit_condition`, which all currently claim "Phase 64 deletes this row" and name `utoipa-axum`. Update the `deny.toml` line 137 comment ("utoipa-axum 0.3 uses pastey, Phase 64"). D-19 says add no Phase 68 note; flag the reading to the owner (RESEARCH Pitfall 3, Open Question 3).
- `chrono` row (lines 373-386, RUSTSEC-2026-0543): already carries the three ADR-0065 triggers and `review_date = "2027-06-30"`; no row edit needed, record the Phase 59-02 commit hash in the D-18 table.
- `chrono-tz` row (lines 388-401, RUSTSEC-2026-0555): predicted fallback (D-09 fails on open `croner-rust` issue #70). Rewrite `why_not_fixable` (remove "Phase 64 deletes this row if the spike lands"), add the stale-tzdata note (bundled tzdata 2025b), set a new `review_date`, and set `revisit_condition` to `croner` >= 5.0.2 with `FixedTimeRule::All` and issue #70 closed (RESEARCH Findings 4 "Fallback row drafting facts"). Update `deny.toml` line 141 comment. If the spike is taken instead, delete the row from all three files in the same commit that removes `chrono-tz` from `Cargo.lock`.

**Prose that no script checks but must be hand-edited** (RESEARCH Pitfall 2): preamble counts ("ten vulnerability-class", "The nineteen live suppressions", line 65 dated note, line 79 interim-row paragraph), `.cargo/audit.toml` "Added 2026-11-20" block (lines 44-50), register preamble "added 2026-11-20 ... owned by the v0.12.0 milestone". Add a closing note in the register's dated-note style (e.g. `*(Count updated 2026-10-19 at the Phase 50 seal: ...)*`, line 65).

**Mirror format to keep** (`deny.toml` lines 119-142: a `[advisories] ignore = [ "ID", # crate (class) — reason ]` array with section comments; `.cargo/audit.toml` lines 51-62 plain `ignore = [ ... ]`).

**Anti-pattern:** do not add an `unsound`-class row to `.cargo/audit.toml`'s ignore array (clause 1 `CLAUSE1_AUDIT_MISMATCH`). Not needed: the three bumps clear all three warnings.

---

### Unsound gate (D-13): `.cargo/audit.toml` and `deny.toml`

**Analog:** none in repo (no `[output]` table today). Use RESEARCH Pattern 3, measured on cargo-audit 0.23.0 / cargo-deny 0.22.3:
```toml
# .cargo/audit.toml  (`quiet` is REQUIRED once an [output] table exists)
[output]
deny = ["unsound"]
quiet = false
```
```toml
# deny.toml, inside [advisories] (line 118 block)
unsound = "all"
```
Ordering: lands after the D-12 bump commit (`cargo update -p rustix -p event-listener -p serial_test`, expected `event-listener` 5.4.2, `rustix` 1.1.6, `scc` gone). Prove red first on the pre-bump lock (`cargo audit -n -f <pre-bump lock copy>` exit 1 `3 denied warnings found`; `cargo deny check advisories` in a scratch workspace with `unsound = "all"` gives three `error[unsound]`), then green. Re-run `make check-workflow-suppressions` (expects `1 cargo audit invocation(s) found; no inline advisory-ignore suppression detected`). Yanked `pin-project-lite` and unmaintained notices stay warnings.

---

### `crates/paladin-storage/src/cron.rs` (D-07 DST pin tests, then the conditional spike)

**Analog:** the file's own `cron::tests` module (lines 156-236). Pin tests are added on the current `croner` 2.2 + `chrono-tz` code and must pass unchanged after any spike.

**Test style to copy** (lines 156-159, 220-235):
```rust
#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    #[test]
    fn next_after_is_timezone_aware() {
        // 09:00 Europe/Berlin (UTC+1 in January) is 08:00 UTC.
        let cron = parse_run_cron("0 9 * * *", "Europe/Berlin").unwrap();
        let start = Utc.with_ymd_and_hms(2026, 1, 1, 0, 0, 0).unwrap();
        let next = cron.next_after(start).unwrap();
        assert_eq!(next, Utc.with_ymd_and_hms(2026, 1, 2, 0, 0, 0).unwrap());
    }
}
```
Error-variant assertion style (lines 196-203, 214-218):
```rust
match err {
    CronParseError::UnknownTimezone { name } => assert_eq!(name, "Mars/Olympus"),
    other => panic!("expected UnknownTimezone, got {other:?}"),
}
assert!(matches!(err, CronParseError::Invalid { .. }));
```
Pin cases (RESEARCH "Recommended DST pin cases", all UTC, today's answers): Berlin `30 2 * * *` spring gap from 2026-03-27T12:00Z gives 03-28T01:30Z, 03-29T01:00Z, 03-30T00:30Z; Berlin `30 2 * * *` fall overlap from 2026-10-23T12:00Z gives 10-24T00:30Z, 10-25T00:30Z once, 10-26T01:30Z; Berlin `0 * * * *` from 2026-10-24T23:30Z gives 10-25T00:00Z, 02:00Z, 03:00Z (croner 5 differs); Berlin `*/15 * * * *` and `0 1,2 * * *` overlap (croner 5 differs); New York gap 2026-03-08 and overlap 2026-11-01; `Australia/Lord_Howe` `15 2 * * *`; `Pacific/Apia` `0 12 * * *` from 2011-12-28T12:00Z ends in `CronParseError::Invalid`; UTC `0 0 31 2 *` gives `NoNextOccurrence`. Test code may use `unwrap()` (house style in this module); library code may not. Run with `cargo test -p paladin-storage --lib cron::` (filter unverified, RESEARCH A6; check the feature set).

**Spike edit surface if D-09 passes** (lines 26-30, 87-91, 103-117, 137-154), all other items keep their shapes:
```rust
use chrono::{DateTime, Utc};
use croner::Cron;
// RunCron { cron: Cron, tz: chrono_tz::Tz }
let tz = chrono_tz::Tz::from_str(timezone).map_err(|_| CronParseError::UnknownTimezone { name: timezone.to_string() })?;
let cron = Cron::new(expr).with_seconds_optional().parse().map_err(|e: croner::errors::CronError| CronParseError::Invalid { message: e.to_string() })?;
// next_after: croner::errors::CronError::TimeSearchLimitExceeded => CronParseError::NoNextOccurrence
```
croner 5 shapes (RESEARCH Code Examples): `CronParser::builder().seconds(Seconds::Optional).build().parse(expr)`, `jiff::tz::TimeZone::get(name)`, `cron.find_next_occurrence(&ts.to_zoned_datetime(tz), false)`; features `croner = ["std","jiff"]`, `jiff = ["std","tzdb-bundle-always"]`. Predicted outcome is fallback, so treat this as conditional.

---

### `MIGRATION.md` (SEC-19 rows)

**Analog:** the 12.2 `from_pool` rows (line 47) and `server_capabilities` row (line 32). Row shape: `| crate | item (path, feature) | what changed | how to adapt | N: reason | req ID |`.

**Copy this shape** (line 47):
```markdown
| `paladin-storage` | `SqliteStore::from_pool` (`crates/...`, feature `sqlite`) | The `pool: SqlitePool` parameter is now sqlx 0.9's `SqlitePool` (SEC-11): a pool built with sqlx 0.8 no longer type-checks ... | Build the pool with sqlx 0.9 ... | N — a dependency major in a public signature (D-00d), invisible to cargo-semver-checks because ...; a manual row with no allowlist entry. | `SEC-11` |
```
New rows (all `paladin-web`, `N`, req `SEC-13`): `agent_openapi_router`, `run_openapi_router`, `thread_openapi_router` (return `utoipa_axum::router::OpenApiRouter`), and `build_openapi`, `openapi_spec`, `docs_router(spec: OpenApi)` (`utoipa::openapi::OpenApi`). Add a 12.3 bullet in the style of line 56 (lock delta by package; `zip` 3.0.0 to 9.4.1; trio versions) and a 12.8 checklist item in the style of line 91. 12.6 stays "No HTTP API change" (reorder-only). Keep `N` rows off the allowlist (`scripts/check-migration-allowlist.sh` reads only `Y` rows). Re-run the SEC-19 sweep with a multi-line pass (RESEARCH Findings 6 note).

---

### Evidence files (`64-SPEC-DIFF.md`, `64-NEGATIVE-RUNS.md`, close-out evidence)

**Analogs:** `63-NEGATIVE-RUNS.md`, `63-CI-EVIDENCE.md`, `62-SEMVER-MEASUREMENT.md`.

**Header pattern** (`63-NEGATIVE-RUNS.md` lines 1-12): title with phase and requirement ids, then `**Phase:**`, `**Plan:**`, `**Written:** <date> (UTC)`, `**Exported HEAD (...):** <full SHA>`, task commit with full SHA and subject, then a sentence stating every figure is command output in a scratch export and the repo was never edited, with tool versions (cargo-deny 0.22.3, rustc 1.97.1, python3 3.13.18; add cargo-audit 0.23.0).

**Sweep table then per-run sections** (lines 16-83): a `| Command | Exit | Result |` table up top, then `### Run (c): control, unmodified tree` style sections each with "Scratch tree:" description and a fenced `$ command ... exit=N` block. Use for the unsound-gate red run (pre-bump lock, `cargo audit -n -f`, scratch `deny.toml`) and the guard-red run on a left-behind `zip` row (`CLAUSE4_PATCHED`, via the existing `ADVISORY_REGISTER_ROOT` seam or a scratch copy). Create scratch trees with `git archive <sha> | tar -x -C <scratch>` and a scratch `CARGO_TARGET_DIR`; no permanent fixture.

**Status table with owner confirmation** (`63-CI-EVIDENCE.md` lines 32-42): `| Item | How measured | SHA | Exit | Date | Result |`, followed by a dated sentence recording the owner's reply and that the executor did not re-run it. Use this for the D-15 owner checklist of OSV alerts 23, 24, 25 (24 and 25 predicted RUSTSEC-2026-0221 and -0205, fixed by the bumps; 23 GHSA-7gcf-g7xr-8hxj unidentified, `osv-scanner` unavailable here, so owner reads the crate off the GitHub alert or runs `osv-scanner --lockfile Cargo.lock` on a networked machine). Mark undone items `not run here`; assume nothing.

**`64-SPEC-DIFF.md` content** (D-03, `62-SEMVER-MEASUREMENT.md` "Tree" section form): before and after commit hashes, raw `git diff -U2 -- crates/paladin-web/openapi.json` (expected 9 hunks, 27+/27-), a table with one row per hunk (line, owning schema, property, class from `reorder-only | schema-shape-equivalent | wire-visible`, one-line reason), and the D-04 result line (`strict-equal: False`, `equal ignoring oneOf/anyOf order: True` expected). Row count must equal `git diff -U2 ... | grep -c '^@@'`. Run the comparison with `python3 -I`.

**D-04 script** (RESEARCH Code Examples; copy from `/tmp/claude-0/s/636508510412/scratchpad/evidence/cmp_spec.py` if still present, else rebuild from this):
```python
def norm(x):
    if isinstance(x, dict):
        r = {}
        for k, v in x.items():
            nv = norm(v)
            if k in ("oneOf", "anyOf") and isinstance(nv, list):
                nv = sorted(nv, key=lambda e: json.dumps(e, sort_keys=True))
            r[k] = nv
        return r
    if isinstance(x, list):
        return [norm(v) for v in x]
    return x
```
Keep it in the phase directory, not under `scripts/` (evidence only, not a gate).

**D-17 / D-18 close-out tables:** D-18 per-row table is drafted in RESEARCH Findings 7 (rmcp -0457/-0462 deleted `311de5b`; libsqlite3-sys -0459 deleted `5484bfc`; zip -0545/-0548 deleted by the D-05 commit; chrono -0543 converted, record Phase 59-02 commit; chrono-tz -0555 fallback row or deleted). D-17 table: four cases with the `MIGRATION.md` line each, plus the fresh sweep. Take both on the final lockfile.

---

## Shared Patterns

### Three-file register agreement
**Source:** `SECURITY-EXCEPTIONS.md` (governance record), `.cargo/audit.toml` (vulnerability class only), `deny.toml` (vulnerability + unmaintained)
**Apply to:** every plan that touches the lock or a register row
Run `./scripts/check-advisory-register.sh` and `bash tests/scripts/check-advisory-register_test.sh` (27/27 expected) before each commit; no intermediate commit may leave the guard red.

### Lock move and row retirement are one commit
**Source:** Phase 63 `5484bfc`; 59 D-12
**Apply to:** the D-05 commit (zip), the spike commit (chrono-tz if taken), any `paste` change

### Red before green
**Source:** 59 D-04; `63-NEGATIVE-RUNS.md`
**Apply to:** the D-13 unsound gate, the spec comparison script (plant a differing member and show non-equal), any guard touched
Record each negative run in `64-NEGATIVE-RUNS.md` with SHA, exit code and output.

### Commit-order constraints
D-07 DST tests commit before any dependency move; D-13 gate commits after the D-12 bumps; D-17/D-18 evidence taken on the final lockfile. Everything editing `Cargo.lock` or the register is serial (RESEARCH wave layout: W1 `64-01` DST pins and `64-02` D-05 in parallel; W2 bumps then gate; W3 spike; W4 close-out).

### Quality gates before each parent-task commit
`cargo test`, `cargo fmt --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings`, `make api-surface`, `make security`, `make check-workflow-suppressions`; conventional-commit message with the project attribution trailers.

### Error handling (cron.rs, if touched)
**Source:** `crates/paladin-storage/src/cron.rs` lines 48-81: every third-party error wrapped into the typed `#[non_exhaustive] CronParseError` (`FieldCount`, `UnknownTimezone`, `Invalid`, `NoNextOccurrence`) with `thiserror`; no `unwrap()`/`expect()` in library code.

## No Analog Found

| File | Role | Data Flow | Reason |
|------|------|-----------|--------|
| `.cargo/audit.toml` `[output] deny = ["unsound"]` and `deny.toml` `unsound = "all"` | config | batch | No existing `[output]` table or `unsound` setting; use RESEARCH Pattern 3 (measured on the pinned tool versions) |
| `64-compare-spec.py` | utility | transform | No order-insensitive JSON comparison exists in `scripts/`; source is the scratchpad `cmp_spec.py` / RESEARCH snippet |
| D-17 completeness table | evidence | doc | One-off by decision; no standing guard exists or is to be written |
| ADR-0065 amendment note | docs | append | Read `.planning/decisions/0065-chrono-chrono-tz-disposition.md` for its existing style before editing (not read here); content fixed by D-08 (dated 2026-12-08, owner decision) |

## Metadata

**Analog search scope:** `crates/paladin-storage/src/cron.rs`, `.cargo/audit.toml`, `deny.toml`, `SECURITY-EXCEPTIONS.md` (rows 343-401), `MIGRATION.md` (12.2, 12.3, 12.8), `.planning/phases/62-*/62-SEMVER-MEASUREMENT.md`, `.planning/phases/63-*/63-NEGATIVE-RUNS.md`, `63-CI-EVIDENCE.md`
**Files scanned:** 8 read in full or in part (plus CONTEXT.md and RESEARCH.md); the `zip` rows near lines 179-260, `scripts/check-advisory-register.sh`, the ADR and `Makefile` were not re-read (RESEARCH measured their behaviour)
**Pattern extraction date:** 2026-12-08

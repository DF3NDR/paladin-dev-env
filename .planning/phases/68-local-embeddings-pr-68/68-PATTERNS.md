# Phase 68: Local Embeddings (PR #68) - Pattern Map

**Mapped:** 2026-12-14
**Files analyzed:** 22 (all modifications except two new files and one new test)
**Analogs found:** 19 / 22 (3 partial or none, see end)

Scope notes: the adapter is already on `main` (`crates/paladin-llm/src/local/embedding.rs`), so most
rows are edits to existing files, and the "analog" is often a sibling edit made in an earlier phase.
Per orchestrator, D-03 (platform-conditional telemetry guard) is NOT mapped: no platform split of
`check_telemetry_disabled` is assigned here. The existing unconditional guard (shown below) is the
code the planner keeps. D-01, D-02, D-04..D-09 stand.

## File Classification

| New/Modified File | Role | Data Flow | Closest Analog | Match Quality |
|---|---|---|---|---|
| `crates/paladin-ports/src/output/embedding_port.rs` (`Embedding`: `#[non_exhaustive]`, `truncated`, `new()`) | model (port value type) | request-response | `VisionError` `#[non_exhaustive]` in `crates/paladin-core/src/platform/container/vision.rs:187-193` | role-match (attr only); constructor/builders have no in-repo analog |
| `crates/paladin-llm/src/local/embedding.rs` (`is_permanent()`, typed `try_new`, runtime-library variants, `check_platform`, count seam) | service / adapter | request-response + file-I/O | `LlmError::transience()` in `crates/paladin-ports/src/output/llm_port.rs:1134`; the file's own `check_telemetry_disabled` / `regular_file_size` | role-match |
| `crates/paladin-llm/src/local/embedding.rs` unit tests (typed assertions, `LengthBackend` fake, platform table) | test | request-response | the file's own `load_err` helper and `telemetry_off` (`:760-790`) | exact (same file) |
| `crates/paladin-llm/tests/local_embedding_real.rs` | test (ignored, real ONNX) | request-response | itself (`adapter()` helper, `:1-30`) | exact |
| In-tree `Embedding` literal call sites (24 literals, 14 files, inventory in RESEARCH) | mixed (mocks, docs, examples) | n/a | `Embedding::new(..)` after D-05 (no existing analog) | none, mechanical |
| `crates/paladin-llm/src/openai/embedding.rs` (`:180`, `:227`) | adapter | request-response | itself | exact |
| `crates/paladin-ports/Cargo.toml` (`[package.metadata.cargo-semver-checks.lints]`) | config | n/a | same table, lines 31-42 | exact |
| `.cargo/semver-checks-allowlist.toml` (2 `[[entry]]`) | config | n/a | the `VisionError` pair, `:54-66` | exact |
| `MIGRATION.md` section 12.2 (one row) | doc / register | n/a | the `VisionError` row (grep `VisionError` in 12.2) | exact |
| `CHANGELOG.md`, `crates/paladin-ports/CHANGELOG.md`, `crates/paladin-llm/CHANGELOG.md` | doc | n/a | existing unreleased entries (`CHANGELOG.md:16`, `crates/paladin-llm/CHANGELOG.md:12`) | exact |
| `Cargo.toml` root (`full` list `:598`, comment `:530-533`) | config | n/a | `qdrant` / `cli` are the nearest "not in default" features; `full` line at `:596` | role-match |
| `crates/paladin-llm/Cargo.toml:60-62` (pin comment) | config | n/a | itself | exact |
| `SECURITY-EXCEPTIONS.md:275-287` + `deny.toml:135` (`paste` row wording) | register | n/a | itself (Phase 64 corrected provenance) | exact |
| `src/lib.rs:190-193` (re-export `LocalEmbeddingError`) | config (facade) | n/a | the adjacent four re-exports | exact |
| Docs lists: `docs/src/api-reference/feature-flags.md`, `docs/src/getting-started/installation.md`, `crates/paladin-llm/src/lib.rs:25`, `crates/paladin-llm/README.md:123`, `docs/src/architecture/crate-map.md:170` | doc | n/a | `crate-map.md:170` (already lists it) | role-match |
| `docs/src/user-guides/memory-management.md:563-607` (setup recipe, Linux scope, Sanctum correction) | doc | n/a | the existing section (rewrite in place) | exact |
| `crates/paladin-llm/src/sampling.rs:32-34` (doc-link fix, Pitfall 6) | doc comment | n/a | `sampling.rs:25-27`, same module, qualified links | exact |
| New test asserting `full` excludes `local-embeddings` (EMBED-02) | test | transform | `crates/paladin-llm/tests/local_embedding_deps.rs:1-50` (shells out to `cargo`) | role-match |
| `.github/workflows/ci.yml` "Coverage summary" step (lcov tripwire) | config (CI) | batch | the step at `ci.yml:1584-1600` | exact |
| `scripts/coverage.sh` + `docs/src/contributing/testing-guide.md` (scope statement) | script / doc | batch | the script's existing scope comments | role-match |
| `68-HUMAN-EVIDENCE.md` (new) | doc | n/a | `64-VERIFICATION.md` frontmatter with `human_verification:` | partial |
| `68-VERIFICATION.md` (`status: human_needed`) | doc | n/a | `60-`, `61-`, `64-VERIFICATION.md` | exact |

## Pattern Assignments

### `crates/paladin-llm/src/local/embedding.rs` (adapter, typed errors + classifier)

**Analog 1:** `LlmError::transience()` in `crates/paladin-ports/src/output/llm_port.rs:1125-1150`.
Copy the shape: one exhaustive `match`, each arm on variant identity only, never on `Display` text,
grouped by permanent/transient with a comment per group. For `is_permanent()` use NO wildcard arm so a
new variant forces a decision (RESEARCH Pattern 1 gives the arm grouping).

```rust
pub fn transience(&self) -> Transience {
    match self {
        LlmError::NetworkError(_) => Transience::Transient,
        LlmError::AuthenticationError(_) => Transience::Permanent,
        LlmError::ModelNotAvailable(_) => Transience::Permanent,
        // ...each variant on its own arm
    }
}
```

**Existing error enum to extend** (`embedding.rs:166-253`): `#[derive(Debug, thiserror::Error)]`,
`#[non_exhaustive]`, struct-like variants with a `path: String` field and a doc line each. New
runtime-library variants (missing, size, digest) copy the `FileMissing` / `FileSize` / `FileDigest`
shape (`:178-211`), including the "refusing to load it" message tail. Keep `FileUnreadable` permanent
and say so in its doc (D-02).

**Constructor to retype (D-01)** (`embedding.rs:587-612`): change `Result<Self, EmbeddingError>` to
`Result<Self, LocalEmbeddingError>`. The body already produces `LocalEmbeddingError` through `?`, so the
only edit is the signature and the `# Errors` doc. Keep the `From<LocalEmbeddingError> for
EmbeddingError` impl (`:255-259`) for `embed_many` / the port path:

```rust
impl From<LocalEmbeddingError> for EmbeddingError {
    fn from(error: LocalEmbeddingError) -> Self {
        EmbeddingError::ProviderError(error.to_string())
    }
}
```

**Guard to keep unchanged (per orchestrator, no platform split)** (`embedding.rs:270-283`):

```rust
fn check_telemetry_disabled(
    lookup: &dyn Fn(&str) -> Option<String>,
) -> Result<(), LocalEmbeddingError> {
    match lookup(TELEMETRY_VARIABLE) {
        Some(value) if value == "1" => Ok(()),
        Some(value) => Err(LocalEmbeddingError::TelemetryNotDisabled { found: format!("{value:?}") }),
        None => Err(LocalEmbeddingError::TelemetryNotDisabled { found: "unset".to_string() }),
    }
}
```

Only the citation text in the module doc (`:16-20`) and the `TelemetryNotDisabled` error message change,
per D-04 (Privacy.md and `telemetry_environment.h`, tag `v1.31.0`, from RESEARCH D-04 table).

**Platform check (D-08):** no codebase analog for a host-injectable platform guard. Model it on
`check_telemetry_disabled`: a free fn taking injected values (`os: &str, arch: &str`) returning
`Result<(), LocalEmbeddingError>`, production passing `std::env::consts::{OS, ARCH}`. Call it at the
runtime-library step in `verify_runtime_library` (`:353-402`), NOT at the top of `try_new_with_env`, so
file-refusal tests stay host-independent (RESEARCH Pattern 2 / Pitfall 5).

**Count seam (D-06):** extend the existing `EmbedBackend` trait (the file's own seam, mocked in unit
tests) to return `(Vec<f32>, usize)` per text and compute `truncated = count > spec.max_length` in
`run_sorted`, not in the real backend. The production literal to change is `embedding.rs:632-637`:

```rust
.map(|vector| Embedding {
    dimension: vector.len(),
    vector,
    model: self.identity.clone(),
    token_count: None,
})
```

After D-05 this becomes `Embedding::new(vector, self.identity.clone(), dim).with_token_count(n).with_truncated(t)`.

**Test pattern to copy** (`embedding.rs:760-790`): the typed-error tests replace the `msg.contains(..)`
assertions. Reuse `config_for`, `telemetry_off` and change `load_err` to return `LocalEmbeddingError`:

```rust
async fn load_err(spec: &'static LocalModelSpec, dir: &Path) -> LocalEmbeddingError {
    match LocalEmbeddingAdapter::try_new_with_env(config_for(dir), spec, telemetry_off).await {
        Err(error) => error,
        Ok(_) => panic!("loading must have been refused"),
    }
}
// assert!(matches!(err, LocalEmbeddingError::FileDigest { .. })); assert!(err.is_permanent());
```

D-02 test: iterate one instance of each setup variant, assert `is_permanent()` and that
`EmbeddingError::from(e)` is `ProviderError` (not `NetworkError` / `RateLimited`).

---

### `crates/paladin-ports/src/output/embedding_port.rs` (model, D-05)

**Analog (attribute only):** `crates/paladin-core/src/platform/container/vision.rs:187-193`, which marks
`VisionError` `#[non_exhaustive]` with a doc sentence naming the plan and reason:

```rust
/// Marked `#[non_exhaustive]` (plan 66-22, WR-06, D-23): later variants are additive, so a
/// downstream `match` needs a wildcard arm.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum VisionError {
```

Apply to `Embedding` at `:354-367` (current derive is `Debug, Clone, Serialize, Deserialize`; add
`#[non_exhaustive]` below it, add `#[serde(default)] pub truncated: bool`, with doc text naming
EMBED-05). The `new` / `with_token_count` / `with_truncated` bodies are given in RESEARCH "Embedding
after D-05"; no existing `Embedding` constructor exists. Convert the three compiled doc tests
(`:314`, `:337`, `:344`) and the `rust` fence inside the one-line trait doc (`:369`) to `Embedding::new`.
Order per Pitfall 4: constructor first, convert all 24 literal sites, then add the attribute.

### Semver / register edits for D-05 (config + doc)

**`.cargo/semver-checks-allowlist.toml`:** copy the two `VisionError` entries (`:54-66`) and change
crate, lint, row and id:

```toml
[[entry]]
crate = "paladin-ports"
lint = "constructible_struct_adds_field"
migration_row = "paladin-ports | `Embedding`"
requirement_id = "EMBED-05"
justification = "Embedding gains `truncated` ... the allow is crate-wide for paladin-ports until the 0.12.0 baseline re-pin retires it."
```

Second block is `lint = "struct_marked_non_exhaustive"`.

**`crates/paladin-ports/Cargo.toml:39-42`:** append the same two ids to
`[package.metadata.cargo-semver-checks.lints]`, `= "allow"`, mirroring the existing
`trait_method_added = "allow"` lines. `check-migration-allowlist.sh` fails unless each crate-wide allow
has a matching allowlist entry.

**`MIGRATION.md` 12.2:** copy the six-cell `VisionError` row format: crate | type with path | what
changed | what a consumer does | `Y — <lints>, suppressed crate-wide ... mirrored in .cargo/semver-checks-allowlist.toml ...` | requirement id (`EMBED-05`). The row's first cell must equal the allowlist `migration_row` string.

---

### `Cargo.toml` root (EMBED-02)

Current lines to edit: comment `:530-533` says "listed in `full` below as an explicit passthrough"
(rewrite: not in `default`, not in `full`); `full = [...]` at `:596-598` contains `"local-embeddings"`
between `"openai-embeddings"` and `"qdrant"` (remove that one token). `qdrant` (excluded from the
coverage scope and optional) is the in-repo precedent for a feature kept out of the gated set.

### `crates/paladin-llm/Cargo.toml:60-62` (EMBED-08 pin comment)

Keep the two dependency lines (`fastembed = { version = "=7.1.0", ... }`, `ort = { version =
"=2.0.0-rc.13", ... }`); replace only the comment. Real reasons (RESEARCH "State of the Art"):
`fastembed 7.1.0` declares `ort =2.0.0-rc.13` and `ort-sys` has `links`, so the direct `ort` must match;
`ort` 2.0 has no stable release; newer `fastembed` needs `ort` rc.15 (a later deliberate upgrade);
the MSRV 1.88 reason lapsed with Phase 63. Soften "no security-patch commitment" (A6, unverified).
Same sentence is repeated at `CHANGELOG.md:16` and `crates/paladin-llm/CHANGELOG.md:12`.

### `SECURITY-EXCEPTIONS.md:275-287` / `deny.toml:135`

Row exists. Edit only `why_not_fixable` (remove "Phase 68 re-examines this row") and
`revisit_condition` wording if needed; keep `id`, `crate = "paste"`, `review_date = "2027-03-01"`.
Verify with `scripts/check-advisory-register.sh` (13 rows). No `.cargo/audit.toml` entry (unmaintained
class, correct).

### `src/lib.rs:190-193` (facade re-export)

Add `LocalEmbeddingError` to the existing four-name `local-embeddings` re-export list (needed because
D-01 makes it a public constructor return type).

### `crates/paladin-llm/src/sampling.rs:32-34` (doc-link fix, Pitfall 6)

**Analog in the same module** (`sampling.rs:25-27`) uses the qualified form that resolves:

```rust
//! carries [`PARAMS_OMITTED_METADATA_KEY`](crate::sampling::PARAMS_OMITTED_METADATA_KEY) in `LlmResponse.metadata`; ...
```

Rewrite lines 33-34 as `[`MAX_TOKENS_REQUESTED_METADATA_KEY`](crate::sampling::MAX_TOKENS_REQUESTED_METADATA_KEY)`
and the `_EFFECTIVE_` twin. Open Question 5 decides whether this lands in Phase 68.

### New `full`-excludes test (EMBED-02) (test, transform)

**Analog:** `crates/paladin-llm/tests/local_embedding_deps.rs:1-50`, which shells out through the
`CARGO` env var and `CARGO_MANIFEST_DIR`, then parses stdout. Imports and spawn pattern:

```rust
use std::path::PathBuf;
use std::process::Command;
let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_string());
let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
let output = Command::new(cargo).current_dir(&manifest_dir).args([...]).output()
    .expect("cargo tree must start");
assert!(output.status.success(), "cargo tree failed: {}", String::from_utf8_lossy(&output.stderr));
```

Use `cargo metadata --no-deps --format-version 1 --offline` at the repo root and assert
`features["full"]` lacks `"local-embeddings"` and `features["default"]` lacks it. Place it in the root
`tests/` directory (siblings: `tests/legacy_removal_guard.rs`, `tests/entity_rename_guard.rs`, guard-style
tests). A shell-script form would follow `tests/scripts/check-*_test.sh`. Not in `paladin-llm` (the facade
`full` lives in the root manifest).

### `.github/workflows/ci.yml` "Coverage summary" step (D-09 tripwire)

**Analog:** the step at `ci.yml:1584-1600`: `set -euo pipefail`, `test -s lcov.info || { echo "::error::..."; exit 1; }`, then an inline `python3 - <<'PY'` that reads `lcov.info`, raising `SystemExit("::error::...")`. Add the tripwire
inside the same Python block (RESEARCH "Coverage tripwire" gives the 3-line body) before the `lf == 0`
check, using the same `::error::` prefix convention. Also add a scope comment to `scripts/coverage.sh`
and a paragraph under "The scope" in `docs/src/contributing/testing-guide.md` (the same section that
already explains `#[ignore]` treatment, around `:538-554`). Do NOT use `#[coverage(off)]` (E0658) or
`--ignore-filename-regex` (unused in repo).

### `crates/paladin-llm/tests/local_embedding_real.rs` (ignored real-weights test)

Edit in place; reuse `adapter()` (`:15-30`). Add assertions: a >512-token text gives `truncated == true`
and `token_count` above 512; a 512-token text gives `truncated == false`; a 513-token text gives true.
Note `try_new` now returns `LocalEmbeddingError`, so the existing `.expect("the local embedder must
load")` still compiles (needs `Debug`, which it derives).

### Docs lists (EMBED-09) and the Sanctum correction (EMBED-07)

No code analog. Copy the row format already present in `docs/src/architecture/crate-map.md:170` (it
names `ORT_DISABLE_TELEMETRY=1`), and add platform scope there. Rows needed at: `feature-flags.md`
(table `:85`, `full` row `:126`, tree `:301`), `installation.md` (`:125` inventory, `:132` `full` row),
`paladin-llm/src/lib.rs:25` table, `paladin-llm/README.md:123`. State "not part of `default` or `full`".
Correct false sentences at `docs/src/user-guides/memory-management.md:604-607` and
`crates/paladin-llm/src/local/embedding.rs:21-23`; verify with `grep -rn "refused by another" docs crates`.
Setup recipe: use the wheel-based skeleton from RESEARCH (pinned bytes are the PyPI wheel member, not
the GitHub tarball; digest `21901b1b…`, 29,352,200 bytes).

### `68-VERIFICATION.md` and `68-HUMAN-EVIDENCE.md`

**Analog:** `.planning/phases/64-utoipa-trio-advisory-register-close-out/64-VERIFICATION.md` frontmatter:

```yaml
---
phase: 64-...
verified: 2026-12-09T02:00:00Z
status: passed          # use human_needed until 68-HUMAN-EVIDENCE.md exists
human_verification:
  - test: "..."
---
```

`60-`, `61-` VERIFICATION files carry `status: human_needed`. No `HUMAN-EVIDENCE` file exists anywhere
under `.planning/phases/`; use the field list in RESEARCH "EMBED-10 evidence content" as the template.

## Shared Patterns

### Typed, layered errors converted at the boundary
**Source:** `crates/paladin-llm/src/local/embedding.rs:255-259` (`From<LocalEmbeddingError> for EmbeddingError`)
**Apply to:** `embedding.rs` only. Constructor returns the typed error (D-01); the port path flattens.

### Variant-identity classifiers
**Source:** `crates/paladin-ports/src/output/llm_port.rs:1134` (`transience`), also `crates/paladin-core/src/platform/container/paladin_error.rs:175`
**Apply to:** `LocalEmbeddingError::is_permanent()`. Never match on rendered message text.

### Deliberate-break trio (allowlist + 12.2 row + crate-wide lint allow)
**Source:** `VisionError` pair at `.cargo/semver-checks-allowlist.toml:54-66`; `paladin-ports/Cargo.toml:39-42`
**Apply to:** the `Embedding` change. Gate: `./scripts/check-migration-allowlist.sh`, `./scripts/check-semver.sh --package paladin-ports`, `make api-surface`.

### Injectable environment for testability
**Source:** `try_new_with_env(config, spec, lookup)` and `telemetry_off` (`embedding.rs:~595`, `:760-790`)
**Apply to:** `check_platform` (inject os/arch) so no test touches process env or depends on the host.

### CI step convention
**Source:** `.github/workflows/ci.yml:1584-1600`
**Apply to:** the coverage tripwire: `::error::` prefix, `set -euo pipefail`, fail-closed on empty input.

## No Analog Found

| File | Role | Data Flow | Reason |
|---|---|---|---|
| `Embedding::new` / `with_token_count` / `with_truncated` builders | model | n/a | No `#[non_exhaustive]` struct with `new` + chained `with_*` in `paladin-ports` to copy; `VisionError` supplies only the attribute. Use RESEARCH "Embedding after D-05"; the `PaladinBuilder` fluent style in `copilot-instructions.md` is the nearest convention |
| `check_platform(os, arch)` | utility | n/a | No platform-scope guard exists; model on `check_telemetry_disabled` (above) |
| `68-HUMAN-EVIDENCE.md` | doc | n/a | No prior evidence file; only `human_needed` VERIFICATION precedents. Use RESEARCH field list |
| Setup recipe / docs rows | doc | n/a | Prose; `crate-map.md:170` is the only existing wording |

## Metadata

**Analog search scope:** `crates/paladin-llm`, `crates/paladin-ports`, `crates/paladin-core` (vision), root `Cargo.toml`, `.cargo/`, `MIGRATION.md`, `tests/`, `.github/workflows/ci.yml`, `.planning/phases/{60..67}`
**Files scanned:** ~25 (targeted reads and greps; the 24 `Embedding` literal sites are taken from RESEARCH's inventory, not re-read)
**Pattern extraction date:** 2026-12-14

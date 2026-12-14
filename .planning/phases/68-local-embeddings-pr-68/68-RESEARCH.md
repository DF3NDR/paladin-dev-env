# Phase 68: Local Embeddings (PR #68) - Research

**Researched:** 2026-12-14
**Domain:** Rust offline embedder (`fastembed` 7.1.0 + `ort` 2.0.0-rc.13 `load-dynamic` over a sha256-pinned ONNX Runtime 1.31.0), hexagonal port change in `paladin-ports`, dependency-security registers, docs and CI gates
**Confidence:** HIGH on repo state, telemetry, tokenizer and Sanctum findings (read from source and binaries); MEDIUM on the human-run items (model weights could not be fetched here)

<user_constraints>
## User Constraints (from CONTEXT.md)

### Locked Decisions

#### Typed setup errors (EMBED-03)
- **D-01:** Setup errors surface as the typed `LocalEmbeddingError` returned directly from the
  adapter constructor (`try_new` / `try_new_with_env`). `EmbeddingError` in `paladin-ports` gains no
  new variants. The `From<LocalEmbeddingError> for EmbeddingError` flatten to `ProviderError(String)`
  stays only for the port-trait path. — **Reversibility:** costly — `LocalEmbeddingError` becomes a
  published constructor return type; changing it later is a semver break for callers.
- **D-02:** `LocalEmbeddingError` gains a documented `is_permanent()` classifier (every setup variant
  true: missing runtime library, missing model file, size or sha256 mismatch, telemetry guard,
  non-regular file). A test asserts no setup variant maps to `NetworkError` or `RateLimited`.

#### Telemetry guard (EMBED-06)
- **D-03:** The `ORT_DISABLE_TELEMETRY=1` env check becomes **platform-conditional**: kept (refusing)
  where ONNX Runtime documents telemetry (Windows), skipped on Linux, the only supported platform.
  `with_telemetry(false)` is still called on every platform. The Windows branch is dormant until
  EMBED-11 (per-platform pins).
- **D-04:** The citation is not decided on the roadmap's claim. The phase researcher verifies from
  ONNX Runtime docs/source what telemetry exists, its platform scope, and whether the env var is
  real. The citation goes into the code comment and the setup recipe. If verification contradicts
  D-03, the researcher reports it and the plan re-opens this decision rather than coding to it.

#### Truncation and token_count (EMBED-05)
- **D-05:** Add `truncated: bool` to `paladin_ports::output::embedding_port::Embedding` and mark the
  struct `#[non_exhaustive]` with a constructor, so future fields are not breaking again. This is a
  **deliberate public break**: update every in-tree `Embedding` literal and doc test, add a
  `MIGRATION.md` §12.2 row and mirrored allowlist entry, run `make api-surface-update`, and add a
  CHANGELOG entry (root and `paladin-ports`). Every other embedder sets `truncated: false` (or its
  real value). — **Reversibility:** one-way — a published field and constructor on a
  `paladin-ports` type; removal is another break.
- **D-06:** `token_count` reports the **real, uncapped** pre-truncation count. `truncated` is true
  iff the input exceeded the 512-token window. Tokenize once. If `fastembed` 7.1.0 cannot expose the
  full encoding, the researcher says so and the planner picks the closest honest alternative (flag
  it, do not silently cap).

#### Sanctum cross-embedder claim (EMBED-07)
- **D-07:** Verify first. `docs/src/user-guides/memory-management.md:605` says a Sanctum snapshot
  built by one embedder is refused by another, but no `model_name` comparison was found in
  `sanctum.rs` during scouting. If verification confirms no refusal exists, **correct the docs**
  (mixing embedders is unsafe; rebuild the snapshot after any embedder or pin change). Do not add
  enforcement code in this phase.

#### Platform scope (EMBED-04)
- **D-08:** The setup recipe states Linux-only (the runtime-library pin is amd64; arm64 is
  unsupported until EMBED-11). A runtime-library sha256 mismatch, or a non-Linux host, fails with a
  typed permanent error that names the platform scope. The feature is not `cfg`-gated to Linux, so
  `--all-features` CI is unaffected on any host.

#### Evidence and coverage (EMBED-10)
- **D-09:** The real-ONNX path (`local_embedding_real.rs`, `#[ignore]`) is excluded from the
  `cargo llvm-cov` denominator through an explicit, documented exclusion. A person runs it with real
  weights and records a dated `68-HUMAN-EVIDENCE.md` (weights and revision, commands, vector
  sanity checks). The phase closes `human_needed` until that file exists. The treatment is stated in
  the docs, and the workspace 82 % floor is re-measured, not assumed (ADR-0006).

Pins decided by the roadmap and not reopened: `fastembed =7.1.0`, `ort =2.0.0-rc.13`, `sha2` 0.10,
`load-dynamic`; `local-embeddings` stays out of `full`; the `paste` row returns because `deny.toml`
uses `all-features = true`.

### Claude's Discretion
- Exact names of the new constructor and the `is_permanent()` classifier's variant grouping.
- Wording of the setup recipe and the `fastembed` / `ort` pin comment (it must state the real
  reason: `ort` 2.0 has no stable release and no security-patch commitment; the MSRV reason lapsed
  with Phase 63).

### Deferred Ideas (OUT OF SCOPE)
- Per-platform ONNX Runtime pins (arm64, macOS, Windows): EMBED-11.
- A second local model spec: EMBED-12.
- `EmbeddingPort` query/document asymmetry: EMBED-13.
- Enforcing embedder identity inside Sanctum snapshots (store `model_name`, refuse a mismatch): possible future phase if the verified claim is false and operators want enforcement.
- Reviewed todos not folded: the five `todo.match-phase` matches (setup-check output order, cargo snippets naming nonexistent features, Codecov silent upload, and similar) are out of scope; the Codecov one belongs to Phase 70.
</user_constraints>

<phase_requirements>
## Phase Requirements

| ID | Description | Research Support |
|----|-------------|------------------|
| EMBED-01 | `LocalEmbeddingAdapter` on `main`, lockfile regenerated (not hand-merged), path-dependency versions corrected | Already on `main` since 2026-12-03. Lock and path deps verified clean at HEAD. Wording needs an owner decision (see "EMBED-01 evidence" and Open Question 1) |
| EMBED-02 | Off by default and not part of `full` | Off by default: verified. In `full`: root `Cargo.toml:598` (one-token fix) |
| EMBED-03 | Each setup failure is a distinct typed error that reads as permanent | Variants exist; constructor flattens them; no classifier; runtime-library failures reuse the model-file variants (see baseline) |
| EMBED-04 | Documented setup recipe with Linux-only scope | No recipe exists. New finding: the pinned library bytes are the PyPI wheel member, not the GitHub tarball (see "Runtime pin provenance") |
| EMBED-05 | `token_count` reported and truncation signalled at 512 | `token_count` is always `None`; no `truncated`. `fastembed` 7.1.0 cannot give the uncapped count in one pass; recommended alternative below |
| EMBED-06 | Telemetry guard kept with cited source or relaxed | **D-03 is contradicted** for the pinned runtime: 1.31.0 ships telemetry on Linux. Keep the guard on every platform; cite Privacy.md and `telemetry_environment.h` |
| EMBED-07 | Sanctum cross-embedder claim verified, code or docs corrected | Verified false: nothing compares `model_name`; only vector dimension is checked. Two statements to correct |
| EMBED-08 | Dependency set passes `make security`; `paste` row kept; pin comment states the real reason | Equivalent of `make security` passes at HEAD; `paste` row already present (Phase 64); pin comment still states the lapsed MSRV reason |
| EMBED-09 | `--all-features` clippy and `cargo doc -D warnings`; three docs list the feature | clippy passes for the feature; **`cargo doc -D warnings` is red at HEAD from a Phase 67 defect**; docs lists missing in 3 of 4 places |
| EMBED-10 | Human-run real-weights evidence; coverage treatment stated | No evidence exists. Coverage treatment is already structurally true (feature not in the gated set); needs stating plus a tripwire |
</phase_requirements>

## Summary

**The planning documents are stale: PR #68 merged on 2026-12-03.** `LocalEmbeddingAdapter`, its tests and the `local-embeddings` feature are on `main` and at HEAD. The phase is therefore a **hardening and closure phase on code that exists**, not a rebase-and-land. Of ten requirements at HEAD, none is fully done as worded except the repo-state half of EMBED-01 and the register half of EMBED-08; EMBED-02, 03, 04, 05, 06, 07, 09 and 10 each need work, and EMBED-06 needs a decision re-opened because the verification D-04 asked for contradicts D-03.

Three findings change the plan. (1) **The telemetry premise behind D-03 is false for the pinned runtime**: ONNX Runtime 1.29.0 and later document, ship and (in 1.31.0) compile in cross-platform 1DS telemetry that is on by default in official Linux builds; `ORT_DISABLE_TELEMETRY` is a real variable that suppresses it entirely, and the API switch does not. I confirmed the collector URL and variable name are inside all three official 1.31.0 Linux libraries, including the pinned one. Skipping the guard on Linux would remove protection exactly on the supported platform. (2) **The pinned runtime bytes (size 29,352,200, sha256 `21901b1b…`) are `onnxruntime/capi/libonnxruntime.so.1.31.0` from the PyPI `manylinux_2_28_x86_64` wheel, not from the GitHub `onnxruntime-linux-x64-1.31.0.tgz`** (whose library is 29,345,384 bytes, sha256 `469849…`). A setup recipe that points operators at the GitHub tarball fails the digest check. (3) `fastembed` 7.1.0 hard-wires truncation and discards the encoding, so the uncapped count cannot come from its single tokenization; the exact alternative is a count-only second tokenization using the public `TextEmbedding::tokenizer` field.

Also confirmed: `make security` equivalents pass at HEAD, the `paste` row exists, the Sanctum "refused across embedders" claim is false (no code compares identity), the coverage floor is not at risk (CI measured 93.01 % against 82 %, and the feature is outside the gated set by construction), and `make api-surface` is expected to be a no-op for D-05 because its baseline never contained `Embedding`. One pre-existing red: `RUSTDOCFLAGS="-D warnings" cargo doc -p paladin-llm --all-features` fails at HEAD on two unresolved links in `crates/paladin-llm/src/sampling.rs:33-34` (Phase 67), which blocks EMBED-09's doc bar until fixed.

**Primary recommendation:** Treat the phase as six slices on existing code: (a) the `paladin-ports` `Embedding` break (D-05), (b) typed errors, classifier, platform scope and the **unconditional** cited telemetry guard in `embedding.rs`, (c) `token_count` / `truncated` through a count-only tokenization behind the existing backend seam, (d) `full` removal, pin comment, `paste` row note and the three docs lists, (e) the setup recipe (wheel-based) and the Sanctum doc corrections, (f) the coverage statement with an lcov tripwire plus `68-HUMAN-EVIDENCE.md` and a `human_needed` verification. Put the five items in "Open Questions" in front of the owner before plans are finalised.

## Architectural Responsibility Map

| Capability | Primary Tier | Secondary Tier | Rationale |
|------------|-------------|----------------|-----------|
| `Embedding` value (`token_count`, `truncated`) | Port / domain contract (`paladin-ports`) | — | The type is the cross-adapter contract; every embedder and consumer builds or reads it |
| Offline embedding, file/library verification, telemetry guard, typed setup errors | Infrastructure adapter (`paladin-llm::local`) | — | Adapter-local concerns; depends inward on `paladin-ports` only |
| Tokenization and truncation | Infrastructure adapter, inside `fastembed` | Adapter seam (`EmbedBackend`) | The window is a model property; the adapter reports it, never enforces policy |
| Sanctum dimension check | Infrastructure adapters (`paladin-memory` in-memory / Qdrant) | Port docs | The only check that exists; identity is not stored or compared |
| Platform scope and model/library placement | Operator / documentation tier | Adapter error text | Setup is performed outside the crate by design; the adapter only refuses and explains |
| Feature gating and `full` membership | Facade `Cargo.toml` | `paladin-llm/Cargo.toml` | Facade forwards, crate owns the optional deps |
| Dependency policy (`paste`, pins) | Policy files (`deny.toml`, `SECURITY-EXCEPTIONS.md`) | `Cargo.toml` comments | Registers are checked by `check-advisory-register.sh` |
| Coverage treatment | CI script (`scripts/coverage.sh`) and docs | ADR-0006 | Scope is set by the gated feature list |

## Per-requirement baseline at HEAD

Evidence is file:line at HEAD (`6d2e05a`) unless noted. "Satisfied" means a reader could close the requirement on this evidence today.

| ID | State | Evidence | Remaining work |
|----|-------|----------|----------------|
| EMBED-01 | **Satisfied in substance**, wording unachievable literally | See next section | Evidence-based closure plus an owner-approved wording change (Open Question 1) |
| EMBED-02 | **Partly** | Off by default: `crates/paladin-llm/Cargo.toml:19` (`default = ["openai","mock"]`), root `Cargo.toml:526` default list, root `Cargo.toml:534` definition. **In `full`: root `Cargo.toml:598`**. Comment at root `Cargo.toml:530-533` says "listed in `full` below as an explicit passthrough" | Remove the token from `full`; rewrite the comment. Docs already describe `full` without it, so docs agree with the target |
| EMBED-03 | **Partly** | Distinct variants: `embedding.rs:171-253` (telemetry, `FileMissing`, `FileNotRegular`, `FileSize`, `FileDigest`, `FileUnreadable`, `RuntimePath`, `RuntimeLoad`, `ModelLoad`, `Inference`, `Worker`). But `try_new` / `try_new_with_env` return `EmbeddingError` (`:587`, `:605`), and `From` flattens to `ProviderError(String)` (`:255-259`). No `is_permanent()`. The runtime library reuses the model-file variants: `verify_runtime_library` (`:353-402`) returns `FileMissing` / `FileSize` / `FileDigest` with `path = libonnxruntime.so.1.31.0`, so "missing runtime library" and "missing model file" are distinct only by a string. Tests match message substrings (`:775-781`, `:883-889`) | D-01 return type, D-02 classifier, distinct runtime-library variants, typed test assertions, facade re-export of `LocalEmbeddingError` (`src/lib.rs:190-193` re-exports four names, not the error) |
| EMBED-04 | **Not** | `memory-management.md:563-607` says "place the files with an explicit setup step of your own"; no sources, no digests, no commands, no platform sentence. No scripts or docs elsewhere reference `PALADIN_LOCAL_*` besides the ignored test | Write the recipe. Source for the library is the PyPI wheel (below) |
| EMBED-05 | **Not** | `token_count: None` at `embedding.rs:638`; no `truncated`; window set at `:485` (`with_max_length(512)`) | D-05 type change, D-06 counting |
| EMBED-06 | **Open, premise contradicted** | Guard is unconditional today (`:270-283`) with an uncited claim in the module doc (`:16-20`) | Keep unconditional and cite (Open Question 2) |
| EMBED-07 | **Not** | False statements at `memory-management.md:604-607` and `embedding.rs:21-23` | Correct both texts |
| EMBED-08 | **Partly** | `paste` row exists: `deny.toml:135`, `SECURITY-EXCEPTIONS.md:275-287` (provenance corrected in Phase 64, review date 2027-03-01); `check-advisory-register.sh` passes (13 rows). Pin comment stale: `crates/paladin-llm/Cargo.toml:60-62` ("builds at MSRV 1.88"), repeated in `CHANGELOG.md:16` and `crates/paladin-llm/CHANGELOG.md:12` | Rewrite the comment and the two changelog sentences; update the `why_not_fixable` text that says "Phase 68 re-examines this row" |
| EMBED-09 | **Partly** | clippy `--features local-embeddings --all-targets -D warnings` exits clean (run 2026-12-14). Docs lists: `docs/src/architecture/crate-map.md:170` has it; **missing** from `docs/src/api-reference/feature-flags.md` (table `:85`, `full` row `:126`, tree `:301`), `docs/src/getting-started/installation.md` (`:94`, `:125`, `:132`) and `paladin-llm` (`src/lib.rs:25` table, `README.md:123` list). **`cargo doc -D warnings` red at HEAD** (below) | Add rows; fix the doc defect or hand it back |
| EMBED-10 | **Not** | `tests/local_embedding_real.rs` has three `#[ignore]` tests; PR body records no real-weights run | Evidence file, coverage statement, `human_needed` |

### EMBED-01 evidence: how the lockfile was resolved, and what is left to do

- **PR state.** `gh api` reports merged 2026-12-03T10:22:36Z, merge commit `b5e7eb8`. [VERIFIED: gh api, orchestrator + `git merge-base`]. CI on `b5e7eb8` is green for every job, including `Build & Test (all-features)`, `Build & Test (full)`, `Code Quality` (clippy and `cargo doc` all-features), `MSRV`, `Coverage`, `License & Dependency Policy`, `Security Audit`, `Semver Checks`, `API Surface Tracking`. [VERIFIED: gh api check-runs]
- **Conflict resolution in `3a06dfe`** (merge of `origin/main` into the PR branch, 2026-12-03T03:57Z): its message lists conflicts in `CHANGELOG.md`, `Cargo.lock` and `crates/paladin-llm/CHANGELOG.md`. Comparing the merge result with the main-side parent `6d5d5dc`: `Cargo.lock` gains 27 packages (`fastembed`, `ort`, `ort-sys`, `tokenizers`, `onig`, `onig_sys`, `esaxx-rs`, `ndarray`, `safetensors`, and so on) and re-points 13 existing dependency edges to versions already in the lock (for example `windows-sys 0.59.0 -> 0.61.2`, `socket2 0.5.10 -> 0.6.3`). The combined diff shows `ahash` resolved to `0.8.15` where the PR side had `0.8.12`, and `paladin-ai` at main's `0.11.1`. That pattern (new packages at newest-compatible versions, edges unified, no version taken from the PR side) is what cargo produces when it adds packages to main's lock; a hand merge would not re-point edges. **The evidence supports "main's lock plus cargo's own resolution".** Git does not record the command, so this is strong inference, not proof. [VERIFIED: git diff of `3a06dfe`; inference on method]
- **Lock at HEAD is exactly what cargo resolves.** `cargo metadata --locked --offline --format-version 1` exits 0 on the all-features graph, which fails if the lock would change, including pruning orphans. No conflict markers in `Cargo.lock`, `CHANGELOG.md` or `crates/paladin-llm/CHANGELOG.md`. Lock holds `fastembed 7.1.0`, `ort 2.0.0-rc.13`, `ort-sys 2.0.0-rc.13`, `tokenizers 0.23.2`, `paste 1.0.15`. [VERIFIED: ran 2026-12-14]
- **Lock was re-resolved after the merge on the final graph.** Phases 60-64 (rmcp 3, sqlx 0.9, utoipa 6, zip 9) each changed the lock with `fastembed` already in the graph. Phase 64 measured `cargo tree --locked --workspace --all-features -i paste` on the settled graph (`SECURITY-EXCEPTIONS.md:279`). So the intent behind "depends on Phase 64" (PR #68's lockfile resolves once on the final graph) holds even though the order was inverted.
- **Path-dependency versions are correct.** Every `path =` dependency in all manifests carries `version = "0.11.1"` (or `=0.11.1` for `paladin-ports -> paladin-core`), equal to the workspace version; the grep for any other value returned nothing, and `scripts/check-version-strings.sh` passes (128 files, 42 Cargo pins). [VERIFIED: ran 2026-12-14]
- **What "rebased, regenerated, not hand-merged" can still mean.** History now holds a merge commit that cannot be redone, and re-doing it would mean rewriting a merged PR on `main`. Realistic options:
  - **A (recommended): close on evidence.** A verification task re-runs the checks above (`cargo metadata --locked`, path-version scan, conflict-marker scan) and records the commit-level evidence. REQUIREMENTS EMBED-01, ROADMAP criterion 1 and CONTEXT `<domain>` are reworded to "is on `main`, lockfile consistent, path versions correct".
  - **B: add a regeneration proof.** In a scratch copy, `cargo generate-lockfile` is not reproducible (it floats every version), so it proves nothing; `cargo update --workspace --dry-run --locked` adds only "lock is stable". Low value over A.
  - **C: revert and re-land.** Not sensible: rewrites history and discards five weeks of green CI.
  This is **an owner decision on wording**, not something evidence settles. Marked Open Question 1.

## Standard Stack

### Core (already in the tree; this phase adds no package)
| Library | Locked version | Purpose | Why standard |
|---------|---------------|---------|--------------|
| `fastembed` | `=7.1.0` (`default-features = false`, `ort-load-dynamic`) | Tokenizer + ONNX session + pooling for `try_new_from_user_defined` | Owner-pinned (ROADMAP). Declares `ort = "=2.0.0-rc.13"` and `tokenizers ^0.23.2` [VERIFIED: index.crates.io] |
| `ort` | `=2.0.0-rc.13` (`load-dynamic`, default features off) | ONNX Runtime binding; `ort::init_from(path)` | Same exact version `fastembed` 7.1.0 requires; `ort-sys` declares `links = "onnxruntime"`, so a second version cannot coexist [VERIFIED: ort-sys `Cargo.toml`] |
| `sha2` | `0.10` (locked 0.10.9) | sha256 of model files and library | `RustCrypto`; 0.11.3 is also in the lock via `rmcp` 3, the two coexist [VERIFIED: Cargo.lock] |
| `tokenizers` | 0.23.2 (transitive, `onig` feature) | Subword tokenizer; source of the `paste` row | Pulled by `fastembed`; `paste 1.0.15` is its proc-macro dependency [VERIFIED: `cargo tree -i paste`] |
| `onig_sys` 69.9.3, `esaxx-rs` 0.1.10 | transitive | C / C++ build scripts under `tokenizers` | Need a C and C++ compiler at build time |

Available but not adopted: `fastembed` 7.8.2 (needs `ort =2.0.0-rc.15`, `rust-version 1.92`), `ort` 2.0.0-rc.15. No stable `ort` 2.x exists. `fastembed` 7.2.0 and later all require rc.15. [VERIFIED: index.crates.io, 2026-12-14]

### Alternatives Considered
| Instead of | Could use | Tradeoff |
|------------|-----------|----------|
| `fastembed =7.1.0` / `ort rc.13` | `fastembed 7.8.2` / `ort rc.15` | Newer, but a deliberate upgrade that re-pins the runtime pairing; MSRV no longer blocks it (1.92 ≤ 1.94). Out of scope: pins are decided |
| Runtime digest from the PyPI wheel | Re-pin to the GitHub tarball library (29,345,384 bytes, `469849977cb60744ea160927e1a3a0643fd4c55c0aff743251c6d293402e334e`) | Cleaner operator story (no pip) but churns the spec constants and every test that names them. Open Question 4 |

**Installation:** none. `cargo build -p paladin-llm --features local-embeddings`.

**Version verification (2026-12-14):** `fastembed 7.1.0` and `ort 2.0.0-rc.13` are the locked versions. Latest on the registry: `fastembed 7.8.2`, `ort 2.0.0-rc.15`. `ort 2.0.0-rc.13` declares `rust-version 1.88`, `rc.14` / `rc.15` declare 1.92. [VERIFIED: sparse index]

## Package Legitimacy Audit

No package is introduced or changed by this phase. All six are in `Cargo.lock` on `main` with green CI and come from owner-locked decisions; the seam was run anyway.

| Package | Registry | Age | Downloads | Source Repo | Verdict | Disposition |
|---------|----------|-----|-----------|-------------|---------|-------------|
| fastembed | crates.io | first published 2023-09 | 283,515/wk | github.com/Anush008/fastembed-rs | OK | Approved (locked, pinned) |
| ort | crates.io | 2022-11 | 973,449/wk | github.com/pykeio/ort | OK | Approved (locked, pinned) |
| ort-sys | crates.io | 2023-11 | 974,095/wk | github.com/pykeio/ort | OK | Approved |
| sha2 | crates.io | 2016-05 | 38,330,641/wk | github.com/RustCrypto/hashes | OK | Approved |
| tokenizers | crates.io | 2019-08 | 1,858,113/wk | github.com/huggingface/tokenizers | OK | Approved |
| paste | crates.io | 2018-11 | 12,073,913/wk | github.com/dtolnay/paste | OK | Approved; unmaintained notice governed by the register row |

**Packages removed due to [SLOP] verdict:** none
**Packages flagged as suspicious [SUS]:** none. (`gsd-tools query package-legitimacy check --ecosystem crates …`, run 2026-12-14; no postinstall concept applies to crates.)

## Architecture Patterns

### System Architecture Diagram

```
Operator (outside the crate)
  places 5 model files + libonnxruntime.so.1.31.0, sets ORT_DISABLE_TELEMETRY=1
        |
        v
LocalEmbeddingAdapter::try_new(config) / try_new_with_env(config, spec, lookup)
  1. telemetry guard (lookup)          --refuse--> LocalEmbeddingError::TelemetryNotDisabled   (permanent)
  2. [new] platform scope check        --refuse--> LocalEmbeddingError::<platform variant>     (permanent)
  3. spawn_blocking(load_backend):
       read_verified x5  (size, sha256, regular file) --refuse--> File* variants               (permanent)
       verify_runtime_library (abs path, size, sha256) --refuse--> [new] runtime-specific variants
       ort::init_from(path).with_telemetry(false).commit()  --refuse--> RuntimeLoad
       fastembed::TextEmbedding::try_new_from_user_defined(bytes)  --refuse--> ModelLoad
        |
        v   Result<Adapter, LocalEmbeddingError>          (D-01: typed, not flattened)

embed_text / embed_batch  (EmbeddingPort)
  empty text -> InvalidInput
  run_sorted: order by length, sub-batches of 8, Mutex<Box<dyn EmbedBackend>> on spawn_blocking
     EmbedBackend::embed(&[&str]) -> vectors            [extend: per-text token_count]
        FastembedBackend: TextEmbedding::embed  (tokenize + truncate at 512 + ORT + CLS pool)
                          + count-only tokenizer clone (truncation off, padding off) -> real count
     check dimension, L2-normalise, restore caller order
     truncated = token_count > spec.max_length
        |
        v
  Vec<Embedding { vector, model: "local:BAAI/bge-small-en-v1.5@<rev>", dimension, token_count, truncated }>
        |
        v  LocalEmbeddingError -> From -> EmbeddingError::ProviderError(String)   (port path only)
```

### Recommended Project Structure (touch list, no new crates)
```
crates/paladin-ports/src/output/embedding_port.rs   # Embedding: #[non_exhaustive], truncated, new(), doc tests
crates/paladin-ports/Cargo.toml                     # semver lint allows (2 more)
crates/paladin-llm/src/local/embedding.rs           # errors, classifier, platform, guard, count, docs
crates/paladin-llm/tests/local_embedding_real.rs    # assert token_count/truncated on real weights
crates/paladin-llm/Cargo.toml                       # pin comment only
Cargo.toml (root)                                   # `full`, feature comment
src/lib.rs                                          # re-export LocalEmbeddingError
docs/ ... CHANGELOG.md x3 ... MIGRATION.md ... .cargo/semver-checks-allowlist.toml
scripts/coverage.sh, docs/src/contributing/testing-guide.md  # coverage statement + tripwire
```

### Pattern 1: Typed constructor error with a total classifier (D-01, D-02)
**What:** constructors return `Result<Self, LocalEmbeddingError>`; `is_permanent()` is an exhaustive `match` (no wildcard) so a new variant forces a decision at compile time. `#[non_exhaustive]` only constrains downstream crates, not the defining crate.
**When to use:** every classifier over a crate-local enum.
```rust
// Illustrative. Variant names for the runtime-library cases are Claude's discretion.
impl LocalEmbeddingError {
    /// True when retrying with the same inputs cannot succeed: every setup refusal.
    #[must_use]
    pub fn is_permanent(&self) -> bool {
        match self {
            Self::TelemetryNotDisabled { .. }
            | Self::FileMissing { .. }
            | Self::FileNotRegular { .. }
            | Self::FileSize { .. }
            | Self::FileDigest { .. }
            | Self::FileUnreadable { .. }
            | Self::RuntimePath { .. }
            | Self::RuntimeLoad { .. }
            | Self::ModelLoad(_) => true,
            Self::Inference(_) | Self::Worker(_) => false,
        }
    }
}
```
**Notes for the planner:**
- Precedent (Phase 66) is `LlmError::transience()` returning `Transience::Permanent` (`crates/paladin-ports/src/output/llm_port.rs:1134`, `PostSendFailure` arm). `EmbeddingError` has no `transience()` and **no retry or fallback layer wraps `EmbeddingPort`** (Aegis `RetryPolicy` and `FallbackLlmAdapter` act on `LlmError` / `PaladinError`). The only retry loop on embeddings is inside `crates/paladin-llm/src/openai/embedding.rs`. So "reads as permanent" on the port path is carried by `ProviderError`'s documented "Retryable: usually no" and the D-02 test (`!matches!(.., NetworkError | RateLimited)`); do not add retry machinery.
- Runtime-library failures should get their own variants (missing, wrong size, wrong digest) so EMBED-03's four named cases are four distinct types. `FileUnreadable` is the one setup variant that can be transient at the OS level (for example `EIO`); D-02 says every setup variant is permanent, so classify it permanent and say so in the doc.
- `try_new` currently returns `EmbeddingError`; the five `load_err`-style tests (`:775`, `:883-891`) must move to matching the typed error, replacing `msg.contains(..)`.
- The feature is unreleased (0.12.0 not published), so the return-type change is not a semver break against the 0.11.1 baseline; the "costly" reversibility in D-01 applies from the first release that carries it.

### Pattern 2: Platform scope as a pure, injectable function (D-08)
**What:** `fn check_platform(os: &str, arch: &str) -> Result<(), LocalEmbeddingError>` returning a permanent variant whose text names "Linux x86_64, glibc 2.28 or newer". Production passes `std::env::consts::{OS, ARCH}`.
**Pitfall:** the unit tests use fixture specs and run on any developer host. If the platform check runs before the fixture checks, `cargo test --all-features` fails on macOS and on Linux arm64 laptops. Run it at the runtime-library step (where it is meaningful), or give it an injectable host, so file-refusal tests stay host-independent. Under D-08 the digest-mismatch message must also name the scope, and should name the pinned artifact (below), since a GitHub-tarball library is the most likely mismatch.

### Pattern 3: Count-only tokenization behind the existing seam (D-06)
See "D-06 verification" and Code Examples.

### Anti-Patterns to Avoid
- **Coding D-03 as written.** It would remove the guard on Linux, the only supported platform, where the pinned runtime ships telemetry.
- **Reporting `min(real, 512)` as `token_count`.** D-06 forbids silent capping; with a capped attention-mask count, a text of exactly 512 tokens and a truncated one look identical.
- **Pointing the recipe at the GitHub release tarball.** Its library fails the pinned digest.
- **Adding `#[coverage(off)]`.** Unstable on stable rustc (`error[E0658]` on 1.97.1, verified). `--ignore-filename-regex` appears nowhere in the repo's gate.
- **Counting truncation from `Encoding::get_overflowing()` sums.** Each overflow chunk gets its own special tokens, so the sum over-counts.

## Don't Hand-Roll

| Problem | Don't Build | Use Instead | Why |
|---------|-------------|-------------|-----|
| sha256 | custom hashing | `sha2` 0.10 (already used) | Already in place |
| Tokenization / token counts | a word-split heuristic | `tokenizers` through the public `fastembed::TextEmbedding::tokenizer` field | Same vocabulary, same special tokens as the model sees |
| Semver-break detection | a manual diff | `cargo-semver-checks 0.50.0` via `scripts/check-semver.sh` | The gate CI runs; both lint ids exist locally |
| Register consistency | manual row counting | `scripts/check-advisory-register.sh`, `scripts/check-migration-allowlist.sh` | CI gates |
| Coverage exclusion | an `--ignore-filename-regex` or nightly attribute | Scope by feature list (existing policy) | `#[coverage(off)]` is unstable; the repo already excludes `qdrant` and vision this way |
| Telemetry control | setting env vars from Rust | The host sets `ORT_DISABLE_TELEMETRY=1`; the crate forbids `unsafe` (`set_var` is `unsafe` in edition 2024) | Existing design |

**Key insight:** every gate this phase touches already exists and is mechanical. The work is aligning claims (docs, comments, registers) with what the code and the vendor binaries do.

## Runtime State Inventory

Not a rename or migration phase. The nearest equivalent is the pre-release state of the feature, recorded here so nothing is assumed:

| Category | Items Found | Action Required |
|----------|-------------|-----------------|
| Stored data | None. The feature is unreleased (0.12.0 unpublished); no vector produced by it has a persisted contract. `Embedding` JSON has no fixtures outside tests (`tests/unit/embedding_port_tests.rs` round-trips its own value) | Add `#[serde(default)]` on `truncated` so any stored 0.11 `Embedding` JSON still deserialises |
| Live service config | None | None |
| OS-registered state | None | None |
| Secrets / env vars | `ORT_DISABLE_TELEMETRY` (read by the adapter and by ONNX Runtime), `PALADIN_LOCAL_EMBEDDER_DIR` and `PALADIN_LOCAL_ORT_PATH` (ignored tests only) | Document in the recipe |
| Build artifacts | `target/` holds prior builds of the ONNX crates; nothing stale after a source change | None |

## Common Pitfalls

### Pitfall 1: Recipe sends operators to the wrong library
**What goes wrong:** the GitHub `onnxruntime-linux-x64-1.31.0.tgz` library is 29,345,384 bytes; the pin expects 29,352,200 bytes. The first real load fails with the digest error.
**Why it happens:** the pin was taken from the PyPI wheel member (verified byte-identical in the cp312 and cp313 `manylinux_2_28_x86_64` wheels). The aarch64 library (25,266,408 bytes) matches neither.
**How to avoid:** the recipe names the wheel, its published sha256, and the member path; the digest error names the pinned artifact (Open Question 4 offers a re-pin instead).
**Warning signs:** `FileDigest` on `libonnxruntime.so.1.31.0` during the human run.

### Pitfall 2: ONNX Runtime silently disables telemetry in CI-like environments, voiding the network evidence
**What goes wrong:** the 150-second "no outbound call" test passes vacuously.
**Why it happens:** ORT 1.31.0 `Initialize()` latches telemetry off when any of `CI`, `TF_BUILD`, `GITHUB_ACTIONS`, `GITLAB_CI`, `CIRCLECI`, `TRAVIS`, `JENKINS_URL`, `CODEBUILD_BUILD_ID`, `BUILDKITE`, `TEAMCITY_VERSION`, `APPVEYOR`, `BITBUCKET_BUILD_NUMBER`, `SYSTEM_TEAMFOUNDATIONCOLLECTIONURI` is set truthy, or when `ORT_RUNNING_UNIT_TESTS` is. An unreadable or oversized value counts as "disabled" (fail-closed). [CITED: `onnxruntime/core/platform/telemetry_environment.h`, tag v1.31.0]
**How to avoid:** the human evidence run records `env | grep -E '^(CI|GITHUB_ACTIONS|…)='` empty, and ideally includes a control run of a bare ORT 1.31.0 session with the variable unset that does connect.

### Pitfall 3: `ort` rc.13 was built for ONNX Runtime 1.28, the pin is 1.31.0
**What goes wrong:** `ort` logs "designed for ONNX Runtime '1.24.x' and may have compatibility issues" at info level (it only refuses a runtime older than the API it asks for).
**Why it happens:** `fastembed 7.1.0` asks `ort` for `api-24`; the `ort` rc.13 README badge says ONNX Runtime v1.28.0. The C API is backward compatible, but nothing in the repo has run this pairing: the PR records no real-weights run. [VERIFIED: `ort-sys` `version.rs`, `fastembed` `Cargo.toml`, `ort` `lib.rs:150-160`]
**How to avoid:** this is exactly what the EMBED-10 human run proves; keep it a hard gate.

### Pitfall 4: `#[non_exhaustive]` breaks every literal, including doc tests
**What goes wrong:** 24 struct literals in 14 files stop compiling (list below), including three compiled doc tests in `paladin-ports` itself, because doc tests build as external crates.
**How to avoid:** introduce the constructor first, convert all sites in one commit, then add the attribute; run `cargo test --workspace --no-run` and `cargo test -p paladin-ports --doc`.

### Pitfall 5: Platform check placed too early fails tests on other hosts
See Pattern 2.

### Pitfall 6: `cargo doc -D warnings` is already red at HEAD
**What goes wrong:** EMBED-09's doc bar cannot pass on this branch whatever Phase 68 does.
**Why:** Phase 67 added `crates/paladin-llm/src/sampling.rs:32-34` (`//!` text linking `[`MAX_TOKENS_REQUESTED_METADATA_KEY`]` and `[`MAX_TOKENS_EFFECTIVE_METADATA_KEY`]`, constants defined at `:90-98`). `RUSTDOCFLAGS="-D warnings" cargo doc -p paladin-llm --all-features --no-deps --locked --offline` fails with `unresolved link` on both (reproduced twice, 2026-12-14). `origin/main` is `d7b3bcb` (2026-12-09, before the Phase 67 commits `82713d0`, `46e74ac`), so this is on the working branch only. [VERIFIED: ran]. Suggested fix, unverified: qualify the links (`crate::sampling::…`) or move the sentence under the constants. Open Question 5.

### Pitfall 7: The module doc and error text over-state what the API switch does
`with_telemetry(false)` calls `DisableTelemetryEvents`, which only stops non-essential events; ORT "may already have emitted a minimal initialization event before the API can be called" (Privacy.md). The existing sentence "the API switch alone does not [stop it]" is right in spirit; tighten it to the cited wording.

## Code Examples

### Count-only tokenization from the public fastembed field (D-06, option A)
```rust
// Source: fastembed 7.1.0 src/text_embedding/init.rs (pub tokenizer field),
//         src/common.rs load_tokenizer (truncation + BatchLongest padding), tokenizers 0.23.2.
// Illustrative: sits inside the real backend, so it is CI-untestable like the rest of that
// struct; keep the arithmetic (`truncated = count > max_length`) in `run_sorted`, behind the seam.
struct FastembedBackend {
    model: fastembed::TextEmbedding,
    counter: tokenizers::Tokenizer, // NB: needs the type name; see note below
}
// Built once after the model: `let mut counter = model.tokenizer.clone();
//   counter.with_truncation(None)?; counter.with_padding(None);`
// Per text: `counter.encode(text, true)?.len()`  // add_special_tokens = true, as fastembed does
```
Note: naming `tokenizers::Tokenizer` needs a direct dependency. To avoid adding one, keep the clone in a closure or store `Box<dyn Fn(&str) -> Result<usize, String> + Send>` built where `model.tokenizer` is in scope (method calls through `Deref` need no import). Either way no new package enters the lock (`tokenizers 0.23.2` is already locked); a direct dependency would need `=0.23.2`, `default-features = false` and the same `onig` feature set to avoid a second feature resolution.

### Extending the seam so the arithmetic is unit-testable without ONNX
```rust
trait EmbedBackend {
    /// One raw vector and one uncapped token count per input text, same order.
    fn embed(&mut self, texts: &[&str]) -> Result<Vec<(Vec<f32>, usize)>, String>;
}
// run_sorted: u32::try_from(count) -> token_count; truncated = count > spec.max_length (512,
// special tokens included). The fake `LengthBackend` returns count = text.len() so a 600-char text
// exercises `truncated == true` and a 512-token boundary case exercises `false`.
```

### `Embedding` after D-05
```rust
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct Embedding {
    pub vector: Vec<f32>,
    pub model: String,
    pub dimension: usize,
    pub token_count: Option<u32>,
    /// True when the input exceeded the model's token window and was cut. Absent in older JSON.
    #[serde(default)]
    pub truncated: bool,
}
impl Embedding {
    /// Keeps `dimension` explicit: several in-tree mocks set it independently of `vector.len()`.
    #[must_use]
    pub fn new(vector: Vec<f32>, model: impl Into<String>, dimension: usize) -> Self { /* token_count None, truncated false */ }
    #[must_use] pub fn with_token_count(mut self, n: u32) -> Self { self.token_count = Some(n); self }
    #[must_use] pub fn with_truncated(mut self, t: bool) -> Self { self.truncated = t; self }
}
```

### Allowlist, register and manifest edits (mirror of the Phase 66 `VisionError` precedent)
- `MIGRATION.md` §12.2: one row, 6 cells: `paladin-ports` | `` `Embedding` (`crates/paladin-ports/src/output/embedding_port.rs`) `` | change text | mitigation (use `Embedding::new(..).with_token_count(..)`; JSON without `truncated` still deserialises) | `Y — … constructible_struct_adds_field and struct_marked_non_exhaustive …` | `EMBED-05`.
- `.cargo/semver-checks-allowlist.toml`: two `[[entry]]` blocks, `crate = "paladin-ports"`, `lint = "constructible_struct_adds_field"` and `lint = "struct_marked_non_exhaustive"`, `migration_row = "paladin-ports | \`Embedding\`"`, `requirement_id = "EMBED-05"`.
- `crates/paladin-ports/Cargo.toml` `[package.metadata.cargo-semver-checks.lints]` gains the same two ids (`= "allow"`). `check-migration-allowlist.sh` fails unless every crate-wide allow is mirrored by an entry.
- Both lint ids exist in the installed `cargo-semver-checks 0.50.0` (`cargo semver-checks --list`, `--explain`). Whether exactly these two fire is `[ASSUMED]` until `./scripts/check-semver.sh --package paladin-ports` is run (it needs the 0.11.1 baseline from the registry, which is reachable here).

### Coverage tripwire for the lcov summary (D-09)
```python
# In the "Coverage summary" step of ci.yml, after reading lcov.info:
# fail if the gated measurement ever instruments the local embedder.
offenders = [l for l in open("lcov.info") if l.startswith("SF:") and "paladin-llm/src/local/" in l]
if offenders: raise SystemExit("::error::local-embeddings entered the gated coverage scope: " + offenders[0])
```

### Setup recipe skeleton (Linux x86_64, glibc >= 2.28)
```bash
# Runtime library: the pinned bytes are the PyPI wheel member, not the GitHub tarball.
# wheel sha256 (PyPI-published, verified here): 5e129d6c56abd53e659cb70f00a108d6824086470ff99c2e47a82e5786563db3  (cp312)
#                                                37fd78cee5160c7a43a1730ccb3682ffd880af9c9e80385d625c0c2f8b125809  (cp313)
curl -fLO https://files.pythonhosted.org/packages/6c/44/1e9e762b95b7da0a8424913a1ed7c38cdaf88624a3c41ddba24ebac88bc9/onnxruntime-1.31.0-cp312-cp312-manylinux_2_28_x86_64.whl
sha256sum onnxruntime-1.31.0-cp312-cp312-manylinux_2_28_x86_64.whl
unzip -j onnxruntime-1.31.0-cp312-cp312-manylinux_2_28_x86_64.whl onnxruntime/capi/libonnxruntime.so.1.31.0 -d "$DIR"
sha256sum "$DIR/libonnxruntime.so.1.31.0"   # 21901b1b02233484b80888c16f4f5473742f796bf5528d5d0c4073dbe9802001, 29352200 bytes
# Model files at the pinned revision (URL layout [ASSUMED], host not reachable from the research sandbox):
# https://huggingface.co/BAAI/bge-small-en-v1.5/resolve/5c38ec7c405ec4b44b94cc5a9bb96e735b38267a/<path>
# paths and sizes: onnx/model.onnx 133093490, tokenizer.json 711396, config.json 743,
#                  special_tokens_map.json 125, tokenizer_config.json 366
export ORT_DISABLE_TELEMETRY=1
```

## D-04 verification (telemetry): D-03 is contradicted

All statements below come from **source files at tag `v1.31.0` of `microsoft/onnxruntime` read through raw.githubusercontent.com, plus the three official 1.31.0 Linux libraries downloaded and string-searched**. I could not open the rendered onnxruntime.ai pages (blocked); `docs/Privacy.md` is the source those pages build from.

| Fact | Source | Tag |
|------|--------|-----|
| Telemetry exists on Linux in official builds, on by default: "for other Windows builds including our official releases, supported Linux architectures, macOS, Android, and iOS, it uses the cross-platform 1DS telemetry SDK … Telemetry is turned ON by default in the official builds" | `docs/Privacy.md` @ v1.31.0 | [CITED] |
| The change landed between 1.28 and 1.29: `docs/Privacy.md` at v1.22.0, v1.26.0 and v1.28.0 says "Currently telemetry is only implemented for Windows builds" (21 lines, no `1DS`, no `ORT_DISABLE_TELEMETRY`); at v1.29.0, 1.29.1, 1.30.0, 1.30.1 and 1.31.0 it describes 1DS and the variable. The roadmap's "Windows builds only" is true of the older docs, which `ort`'s own rustdoc links (`v1.28.0` `windows/telemetry.cc`) | Privacy.md at the listed tags | [VERIFIED] |
| `ORT_DISABLE_TELEMETRY` is real: "Set `ORT_DISABLE_TELEMETRY=1` before ONNX Runtime initializes. On all builds with 1DS telemetry, this prevents the uploader, events, and persistent device identifier from being created for the process lifetime. The legacy Windows TraceLogging backend does not use this environment variable." | `docs/Privacy.md` §Disabling Telemetry | [CITED] |
| Truthy values accepted (trimmed, case-insensitive): `1`, `true`, `yes`, `on`, `y`; unreadable or oversized value is treated as disabled | `onnxruntime/core/platform/telemetry_environment.h` `IsTelemetryDisabledByEnvironment` | [CITED] |
| `Initialize()` latches telemetry off irreversibly if CI variables, `ORT_RUNNING_UNIT_TESTS` or the opt-out variable are set; otherwise it builds the uploader with collector `https://mobile.events.data.microsoft.com/OneCollector/1.0` | `core/platform/telemetry_1ds.cc` `OneDsTelemetry::Initialize` | [CITED] |
| The API switch is weaker: `DisableTelemetryEvents` sets `enabled_ = false`; Privacy.md: the API "can suppress non-essential telemetry. ONNX Runtime may already have emitted a minimal initialization event before the API can be called" | `telemetry_1ds.cc`, Privacy.md | [CITED] |
| POSIX builds use `OneDsTelemetry` under `USE_1DS_TELEMETRY` | `core/platform/posix/env.cc` | [CITED] |
| **Binary check:** the strings `mobile.events.data.microsoft.com`, `OneCollector` and `ORT_DISABLE_TELEMETRY` are present in all three of: the pinned PyPI-wheel library (29,352,200 bytes, `21901b1b…`), the GitHub x64 tarball library, the GitHub aarch64 tarball library | downloaded and byte-searched 2026-12-14 | [VERIFIED] |
| `ort` rc.13 `with_telemetry(false)` calls `DisableTelemetryEvents` on the environment it creates; `commit()` returns `false` and is ignored when the host already created an environment, so the adapter cannot rely on it | `ort-2.0.0-rc.13/src/environment.rs:499-520, 630-640` | [VERIFIED] |

**Consequences for the plan.** D-03 would skip the guard on Linux; for the pinned runtime that removes the only complete off-switch on the only supported platform. On Windows the picture is also not "guard only there": official Windows releases use 1DS and honour the variable; only the Windows-apps/ETW backend ignores it. A platform split therefore has no correct shape at 1.31.0. **Recommended resolution (Open Question 2):** keep the guard unconditional on every platform (EMBED-06 explicitly allows "kept with a cited source"), call `with_telemetry(false)` as today, put the Privacy.md and `telemetry_environment.h` citations (tag `v1.31.0`) in the code comment, the error text and the recipe, state that the accepted value is exactly `1` (ORT accepts more), and say that the API switch is partial. The ONNX Runtime pin choice is not reopened; an older runtime (<= 1.28) would lack Linux telemetry but would need a new digest and is a pin change owned by EMBED-11 territory.

## D-06 verification (token_count and truncation in fastembed 7.1.0)

**`fastembed` 7.1.0 cannot expose the full encoding in its single tokenization.** [VERIFIED: source read]
- `load_tokenizer` (`src/common.rs:154-198`) installs `with_truncation(max_length)` and `BatchLongest` padding on the tokenizer. `max_length = min(adapter's 512, tokenizer_config model_max_length)`.
- `TextEmbedding::transform` calls the **`pub(crate)`** `encode_batch`, which copies ids, attention mask and type ids into arrays and drops the `Encoding` values, including `get_overflowing()`.
- What a single pass does expose: `transform` returns `EmbeddingOutput::into_raw() -> Vec<SingleBatchOutput>` with a public `attention_mask_array: Array2<i64>`, whose row sums are the **capped** per-text count. A text of exactly 512 tokens and a longer one both read 512.
- `TextEmbedding` has a **public** field `pub tokenizer: tokenizers::Tokenizer` (`src/text_embedding/init.rs:205`); `Tokenizer` is `Clone`, derefs to `TokenizerImpl`, and `with_truncation(None)` / `with_padding(None)` / `encode(text, true)` are public in `tokenizers 0.23.2`. `fastembed::output::transformer_with_precedence` is also public (so a `transform` + own export is possible).

**Options, in order of recommendation:**
1. **A (recommended): count-only second tokenization.** Clone the public tokenizer once after load, turn truncation and padding off, call `encode(text, true)` per text. Exact (same vocabulary, special tokens included, like the model input), simple, unit-testable through the seam. Cost: tokenizing twice; tokenization is small next to the ONNX pass. It does not meet "tokenize once" literally.
2. **B: `transform` + attention-mask counts, re-tokenize only when the capped count equals the window.** Single tokenization for every input under 512, exact everywhere, but needs `transform` and a reimplemented export (pooling and output precedence) — more code in the CI-untestable backend.
3. **C: report the capped count.** Rejected by D-06.

State plainly in the docs that `token_count` counts special tokens (`[CLS]`, `[SEP]`) and that `truncated` means count > 512. This is a flagged deviation from D-06's "tokenize once": Open Question 3.

## D-07 verification (Sanctum and embedder identity)

**There is no refusal anywhere.** [VERIFIED: grep and read]
- `model_name` on `EmbeddingPort` is declared once (`embedding_port.rs:421`) and implemented by the adapters and test mocks; the only call sites in the whole repo are two unit assertions (`openai_embedding_tests.rs:249`, `token_counter.rs:146`, the latter unrelated). Nothing in `paladin-memory`, `paladin-battalion` or `src/` reads it, and nothing reads `Embedding.model`.
- `SanctumEntry` stores `embedding` and `dimension` only (`crates/paladin-core/src/platform/container/sanctum.rs:211-236`); the in-memory adapter (`in_memory_adapter.rs:111-120`) and the Qdrant adapter (`qdrant_adapter.rs:139-143`, `411-415`) validate **dimension** and nothing else. The word "snapshot" does not occur in any Sanctum source; in the docs it means a Qdrant collection backup (`docs/src/appendix/sanctum-deployment.md:588-676`).
- So two different 384-dimension embedders, or the same model at a different revision, are accepted into one collection. The port's own docs already list this as a pitfall (`sanctum_port.rs` "Using different embedding models in same collection (invalid similarity)"; `embedding_port.rs` "Mixing embeddings from different models").
- **Statements to correct** (D-07 says docs, no enforcement): `docs/src/user-guides/memory-management.md:604-607` ("A Sanctum snapshot built by one embedder is refused by another") and `crates/paladin-llm/src/local/embedding.rs:21-23` ("so a snapshot built by one embedder is never reused by another"). Replacement meaning: the identity string differs per embedder and revision, nothing enforces it, mixing is unsafe, rebuild after any embedder or pin change.

## Verifications handed over by the roadmap

| Item | Result |
|------|--------|
| C toolchain in every CI image | **Closed for the images that build the feature.** `ubuntu-latest` builds `onig_sys` and `esaxx-rs`: `Build & Test (all-features)`, `(full)`, `Code Quality`, `Crate Isolation (paladin-llm)` (`--all-features`) are green on `b5e7eb8` and the 2026-12-09 `main` run. `Dockerfile`, `Dockerfile.server` and `.devcontainer/Dockerfile.dev` install `g++`. Release binaries build `--features cli,web-server` only (`release.yml:336-338`), so no cross-compile of the C++ crates. The research sandbox has `cc`, `g++`, `clang`. [VERIFIED] |
| `cargo tree --offline` on a cold cache | **Closed in practice.** The guard test's exact command exits 0 here with 350 lines and none of `hf-hub`, `ureq`, `reqwest`, `native-tls`, `rustls`; `fastembed`, `ort`, `tokenizers`, `sha2` present. On a cold cache `cargo test` must download the feature's packages before the test target can compile, and the test's graph is a subset of what that build fetched; only a hand-run of the test binary against an empty registry would fail. [VERIFIED command; inference on cold cache] |
| Licences and advisories for the new packages | **Closed.** `cargo deny --offline check` prints `advisories ok, bans ok, licenses ok, sources ok`; `cargo audit --no-fetch` exits 0 ("9 allowed warnings", the `paste` notice among them, none against `fastembed`, `ort`, `ort-sys`, `tokenizers`, `sha2`). Both advisory caches are at commit `65a1036c` dated 2026-12-14 16:56. This is the equivalent of `make security`, not `make security` itself. `scripts/check-advisory-register.sh` passes (13 rows, 13 `deny.toml`, 4 `audit.toml`). [VERIFIED: ran] |
| Current state of the `paste` rows | `deny.toml:135` present; `SECURITY-EXCEPTIONS.md:275-287` present with tokenizers provenance; **no `paste` entry in `.cargo/audit.toml`, correctly**: `cargo audit` is configured to deny the `unsound` class only (`[output] deny = ["unsound"]`) and `paste` is unmaintained-class. `deny` detects the row (no `advisory-not-detected` for line 135). `cargo tree --locked --workspace --all-features -e normal,build,dev -i paste` still shows `paste -> tokenizers -> fastembed -> paladin-llm` only. The newest `tokenizers` that drops `paste` is `1.0.0-rc.2`+ (not allowed by `fastembed`'s `^0.23.2`). [VERIFIED] |
| Real-weights run in this sandbox | **Not possible**: `huggingface.co` refused. The pinned runtime library **was** obtainable (PyPI and GitHub release assets are reachable) and byte-verified against the pin. Model-file sizes and digests in `LOCAL_BGE_SMALL_SPEC` could not be checked. [VERIFIED / not verifiable] |

## Inventories for sizing

### `Embedding` struct literals (D-05 blast radius): 24 literals, 14 files
| File | Lines | Kind |
|------|-------|------|
| `crates/paladin-ports/src/output/embedding_port.rs` | 314, 337, 344 (compiled doc tests); 369 (inside the one-physical-line trait doc, a `rust` fence) | docs |
| `crates/paladin-llm/src/openai/embedding.rs` | 180, 227 | production (set `truncated: false`; note batch `token_count` is an average, `prompt_tokens / n`) |
| `crates/paladin-llm/src/local/embedding.rs` | 634 | production (the new values) |
| `crates/paladin-memory/src/services/rag_retrieval_service.rs` | 544, 555 | test mock |
| `crates/paladin-memory/src/services/memory_extraction_service.rs` | 445, 462 | test mock |
| `crates/paladin-memory/src/vault/semantic.rs` | 308 | test mock |
| `crates/paladin-battalion/src/grove_service.rs` | 810 | test mock |
| `src/application/services/paladin/paladin_builder.rs` | 3342, 3359 | test mock |
| `src/application/services/paladin/paladin_execution_service.rs` | 10340 | test mock |
| `crates/doc-examples/src/sanctum_vector_memory.rs` | 28 | doc example crate |
| `examples/sanctum_rag_retrieval.rs` | 70 | example |
| `tests/integration/rag_integration_tests.rs` | 223 | test |
| `tests/integration/rag_commissary_test.rs` | 45 | test |
| `tests/unit/embedding_port_tests.rs` | 45, 60, 73, 91 | test (one serde round-trip) |

No benches and no markdown snippets construct it (`ml_port.rs:57` is an unrelated enum variant). No JSON fixture embeds an `Embedding`. [VERIFIED: grep]

### Where features and the contents of `full` are enumerated (EMBED-02, EMBED-09)
| Place | Needs |
|-------|-------|
| `Cargo.toml:534` (definition), `:530-533` (comment), `:598` (`full`) | Remove from `full`; fix comment |
| `docs/src/api-reference/feature-flags.md` `:85` table, `:126` `full` row, `:301` tree, `:29-34` Default vs Full | Add a `local-embeddings` row stating "not part of `default` or `full`"; tree entry |
| `docs/src/getting-started/installation.md` `:94` (profile table, optional), `:125` inventory, `:132` `full` row | Add inventory row; `full` row already correct once the token is removed |
| `crates/paladin-llm/src/lib.rs:25` table; `crates/paladin-llm/README.md:123` list | Add the row / bullet |
| `docs/src/architecture/crate-map.md:170` | Already listed (mentions `ORT_DISABLE_TELEMETRY=1`); add platform scope; `:261` facade table and `docs/src/api-reference/crate-map.md:113,137` optional |
| `.github/workflows/feature-flags.yml` legs (`full` at `:56`, `all-features` at `:52`) | No change; after the edit only the `all-features` leg compiles the feature (and runs `local_embedding_deps`) |
| `ci.yml:71,82,388,611-613` | All `--all-features`; unaffected |
| `release.yml:336-338`, `Dockerfile*` | Do not build the feature |
| No script or test parses `full` or the docs tables | Verified by grep: nothing to keep in sync mechanically |

### Coverage (D-09)
- Gate: `scripts/coverage.sh` → `cargo llvm-cov --workspace --features integration-tests,llm-all … --fail-under-lines 82` (floor `COVERAGE_FLOOR`, default 82); CI `coverage` job pins `cargo-llvm-cov@0.8.7`. `local-embeddings` is not in `integration-tests = []` or `llm-all`, so **`src/local/embedding.rs` is not compiled, not instrumented and not in the denominator**; `tests/` files are excluded by cargo-llvm-cov's default regex [CITED: cargo-llvm-cov README, default exclusions]; `#[ignore]` tests are outside both numerator and denominator (`docs/src/contributing/testing-guide.md:538-554`, ADR-0006 Phase 15 amendment). That is the same by-construction treatment `qdrant` and the vision suites already get.
- No exclusion mechanism exists in the repo (`#[coverage(off)]` and `--ignore-filename-regex` are used nowhere). `#[coverage(off)]` is rejected by stable rustc 1.97.1 (`E0658`, run here), so it cannot be used. [VERIFIED]
- **Re-measure:** `cargo-llvm-cov` is not installed and the gate needs Redis and RustFS, so the figure can only come from CI. Baselines from the CI log: **93.01 %** (174,701 / 187,831 lines, main run 2026-12-09) and 92.89 % at the PR #68 merge. Even if all ~600 production lines of the embedder were counted and missed, the figure would be about 92.7 %. The floor is not at risk.
- **Recommended D-09 treatment:** state the policy in `docs/src/contributing/testing-guide.md` ("The scope" section), add a comment in `scripts/coverage.sh`, add the lcov tripwire above, add an ADR-0006 note, and read the `Lines:` figure from the phase PR's `Coverage` job for the evidence file. The "explicit exclusion" in D-09 is the feature-list scope plus the tripwire.

## State of the Art

| Old approach | Current approach | When changed | Impact |
|--------------|------------------|--------------|--------|
| ORT telemetry on Windows only (ETW/TraceLogging) | Cross-platform 1DS, on by default in official builds; `ORT_DISABLE_TELEMETRY` full opt-out | ORT 1.29.0 (docs at v1.28.0 vs v1.29.0) | D-03's premise is out of date for the pinned 1.31.0 |
| `fastembed` exact pin for MSRV 1.88 | MSRV is 1.94, so `fastembed` 7.2-7.8 / `ort` rc.14-rc.15 (rust-version 1.92) are allowed | Phase 63 (sqlx 0.9) | Pin rationale is now "no stable `ort` 2.x, and `fastembed` 7.1.0 hard-requires `ort =…rc.13`" |

**Deprecated / outdated:** the CHANGELOG sentences "so `paladin-llm` still builds at the workspace MSRV 1.88" and "(`7.1.0` keeps the crate at MSRV 1.88)"; the planning docs' "unmerged branch to rebase" framing; `origin/feature/local-embeddings` is a stale local ref (the remote no longer advertises it).

**Real reasons for the pin comment** (EMBED-08): (1) `fastembed 7.1.0` declares `ort =2.0.0-rc.13`, and `ort-sys` has `links = "onnxruntime"`, so the direct `ort` dependency (needed for `load-dynamic` and `init_from`) must be exactly that version [VERIFIED]; (2) `ort` 2.0 has no stable release, only release candidates, so there is no stable line to float on [VERIFIED: 45 versions, none stable 2.x]; (3) newer `fastembed` needs `ort rc.15`, a deliberate later upgrade not blocked by MSRV any more [VERIFIED]; (4) "no security-patch commitment" for `ort` is the roadmap's claim and is `[ASSUMED]` here (not verifiable from source).

## Assumptions Log

| # | Claim | Section | Risk if Wrong |
|---|-------|---------|---------------|
| A1 | Hugging Face URL layout `https://huggingface.co/BAAI/bge-small-en-v1.5/resolve/<rev>/<path>` serves the five files | Setup recipe | Recipe URLs wrong; the human run corrects them |
| A2 | The five pinned model-file sizes and sha256 values in `LOCAL_BGE_SMALL_SPEC` match that revision | Standard Stack, EMBED-10 | First real load fails with a digest error; the human run settles it |
| A3 | `ort` rc.13 + ONNX Runtime 1.31.0 (API 24 vs minor 31) load and run correctly | Pitfall 3 | Real run fails or misbehaves; Phase 68 blocked on the pin |
| A4 | The two lints fire exactly as named when `Embedding` changes | Code Examples | An extra lint appears; the allowlist and Cargo table need one more entry (measure with `check-semver.sh`) |
| A5 | `make api-surface` / `api-surface-update` is a no-op for D-05 (baseline holds only the root `paladin` crate with default features and contains no `Embedding`) | Inventories | A diff appears and must be committed; cheap to confirm: the `nightly-2026-09-20` toolchain and `cargo-public-api` are installed |
| A6 | "no security-patch commitment" for `ort` (roadmap's wording) | State of the Art | Pin comment overstates; soften to "no stable release" |
| A7 | glibc 2.28 or newer is the real floor (from the wheel tag `manylinux_2_28`; the tarball's floor is not stated) | Platform scope | Recipe claims too much or too little |
| A8 | The effective token window equals `spec.max_length` (512) because `tokenizer_config.json` `model_max_length` is 512 | D-06 | `truncated` would mis-fire if the file said less; the real test should assert it |
| A9 | The PyPI cp312 and cp313 x86_64 wheels carry the pinned library; other cp versions (cp310, cp311, cp314) were not checked | Recipe | Recipe names only the two verified wheels |

## Open Questions (RESOLVED)

All five were settled by the owner at plan-phase on 2026-12-14 and recorded in 68-CONTEXT.md. The
text of each question is kept as written; the `RESOLVED` line under each one is the decision.

1. **EMBED-01 wording (needs an explicit owner decision).**
   - Known: merged, lock consistent, path versions correct, resolution method inferred as cargo's.
   - Unclear: whether the owner accepts closing on evidence and rewording REQUIREMENTS EMBED-01, ROADMAP criterion 1 and CONTEXT `<domain>`.
   - Recommendation: Option A. Do not pick silently.
   - **RESOLVED (D-11):** Option A, as recommended. EMBED-01 closes on re-run evidence. REQUIREMENTS EMBED-01, ROADMAP criterion 1 and CONTEXT `<domain>` are reworded to describe the merged state, with no rebase and no revert (plan 68-09 Task 1).
2. **D-03 re-opened (needs owner confirmation; D-04 requires it).**
   - Known: the pinned runtime carries Linux telemetry; the variable is real and the only full opt-out.
   - Recommendation: unconditional guard, cited; drop the Windows-only branch (it has no correct shape at 1.31.0).
   - **RESOLVED (D-03, revised):** as recommended. The `ORT_DISABLE_TELEMETRY=1` guard stays unconditional on every platform and is cited to `docs/Privacy.md` and `telemetry_environment.h` at `v1.31.0`; `with_telemetry(false)` is kept but described as partial (plans 68-06 Task 3 and 68-08 Task 1).
3. **D-06 "tokenize once".**
   - Known: not exactly achievable through `fastembed` 7.1.0; option A is exact with two tokenizations, option B keeps one pass for inputs under the window.
   - Recommendation: A, documented. Confirm.
   - **RESOLVED (D-06, amended):** option A, as recommended. `token_count` is the real, uncapped count from a second, count-only tokenization (special tokens included), and the "tokenize once" requirement is withdrawn with the deviation documented (plan 68-07 Task 1).
4. **Runtime pin source (EMBED-04, D-08).**
   - Known: the pin is the PyPI wheel member.
   - Choice: keep the pin and write the wheel-based recipe (recommended: no constant churn, both artifacts are official), or re-pin to the GitHub tarball library.
   - **RESOLVED (D-10), overriding the recommendation above:** the owner chose to re-pin to the GitHub release tarball library (`onnxruntime-linux-x64-1.31.0.tgz`, `libonnxruntime.so.1.31.0`, 29,345,384 bytes, sha256 `469849977cb60744ea160927e1a3a0643fd4c55c0aff743251c6d293402e334e`), re-verified against a freshly downloaded tarball before the constants change. The wheel-based recipe is superseded (plans 68-06 Task 2 and 68-08).
5. **`cargo doc -D warnings` red from Phase 67.**
   - Known: two unresolved links, `sampling.rs:33-34`.
   - Choice: fix inside Phase 68 as a one-line prerequisite (recommended, since EMBED-09 cannot pass otherwise) or have Phase 67 own it.
   - **RESOLVED (CONTEXT, Claude's Discretion):** fixed inside Phase 68 as the EMBED-09 prerequisite, as recommended (plan 68-03 Task 1).

## Environment Availability

| Dependency | Required By | Available | Version | Fallback |
|------------|------------|-----------|---------|----------|
| rustc / cargo | all | yes | 1.97.1 (MSRV toolchain 1.94.0 also installed) | — |
| `nightly-2026-09-20` + `cargo-public-api` | `make api-surface` | yes | pinned dated nightly | — |
| `cargo-semver-checks` | D-05 measurement | yes | 0.50.0 | — |
| `cargo-audit`, `cargo-deny` | EMBED-08 | yes | caches at 2026-12-14 | — |
| `cargo-llvm-cov` | D-09 re-measure | **no** | — | read the CI `Coverage` job log (`Lines:` line) |
| C and C++ compiler | `onig_sys`, `esaxx-rs` | yes | `cc`, `g++`, `clang` | — |
| Redis, RustFS | coverage script | no (CI services) | — | CI only |
| `gh` | CI evidence | yes, this repo only | — | — |
| `huggingface.co` | model weights | **no** (proxy 403) | — | human run on a networked host |
| GitHub release assets, PyPI JSON and file hosts | runtime library | **yes** (reached during research, beyond the allowlist the orchestrator listed) | 1.31.0 | — |
| Real-weights host with network | EMBED-10 | no | — | a person; evidence file |

**Missing with no fallback:** none for planning. EMBED-10 cannot complete in the sandbox by design (human gate).

## Validation Architecture

### Test Framework
| Property | Value |
|----------|-------|
| Framework | `cargo test` (Rust 2024), `tokio::test`; shell gates under `scripts/` |
| Config file | none; feature `local-embeddings`; `[[test]] required-features` in `crates/paladin-llm/Cargo.toml:105-111` |
| Quick run command | `cargo test -p paladin-llm --features local-embeddings --lib local::embedding --locked` (11 tests pass at HEAD, ran 2026-12-14, ~1m38s warm compile) |
| Full suite command | `cargo test` and `cargo test --workspace --all-features --no-run` for compile reach; CI runs the full matrix |

### Phase Requirements → Test Map
| Req ID | Behavior | Test Type | Automated Command | File Exists? |
|--------|----------|-----------|-------------------|-------------|
| EMBED-01 | lock consistent; path versions equal workspace version | gate | `cargo metadata --locked --offline --format-version 1 >/dev/null`; `./scripts/check-version-strings.sh` | yes |
| EMBED-02 | feature absent from `default` and `full` | unit/gate | a test or script asserting `full` lacks it (none exists; add one, for example in `tests/` parsing `cargo metadata`) | no, Wave 0 |
| EMBED-03 | each setup refusal is a distinct typed variant; `is_permanent()` true for all; port flatten is never `NetworkError` / `RateLimited` | unit | `cargo test -p paladin-llm --features local-embeddings --lib local::embedding` | partly (existing tests assert strings) |
| EMBED-04 | recipe present; platform scope named in the typed error | unit + doc review | `check_platform` table test; docs grep in verification | no, Wave 0 |
| EMBED-05 | `token_count` real, `truncated` iff > 512; boundary 512 vs 513 | unit (fake backend) + ignored real | seam test in `embedding.rs`; `cargo test -p paladin-llm --features local-embeddings --test local_embedding_real -- --ignored` | no, Wave 0 |
| EMBED-05 (port) | `Embedding::new`, serde default, `non_exhaustive` | unit + doc | `cargo test -p paladin-ports` ; `tests/unit/embedding_port_tests.rs` | partly |
| EMBED-06 | guard refuses unset, `0`, empty; accepts `1`; citation present | unit | existing `refuses_without_telemetry_disabled` (retarget to the typed error) | yes |
| EMBED-07 | docs no longer claim a refusal | review + grep | `grep -rn "refused by another" docs crates` returns nothing | no, Wave 0 |
| EMBED-08 | deny and audit pass; register consistent; pin comment true | gate | `cargo audit --no-fetch`; `cargo deny check`; `./scripts/check-advisory-register.sh` | yes |
| EMBED-09 | clippy and doc bars; docs rows | gate | `cargo clippy --workspace --all-targets --all-features -- -D warnings`; `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --all-features --no-deps` | yes (doc currently red, Pitfall 6) |
| D-05 | allowlist set-equality; semver lints; API baseline | gate | `./scripts/check-migration-allowlist.sh`; `./scripts/check-semver.sh --package paladin-ports`; `make api-surface` | yes |
| EMBED-10 | evidence file exists; coverage tripwire; floor | manual + CI | `68-HUMAN-EVIDENCE.md`; CI `Coverage` job | no, human |

### Sampling Rate
- **Per task commit:** quick run command above (and `cargo test -p paladin-ports` when `Embedding` changes).
- **Per wave merge:** `cargo clippy --workspace --all-targets --all-features -- -D warnings`, `./scripts/check-migration-allowlist.sh`, `./scripts/check-advisory-register.sh`, `cargo test --workspace --all-features --no-run`.
- **Phase gate:** full suite green in CI, doc bar green, then `/gsd-verify-work`; closes `human_needed` until `68-HUMAN-EVIDENCE.md` exists (precedent: `status: human_needed` in `60-`, `61-`, `64-VERIFICATION.md`).

### Wave 0 Gaps
- [ ] Seam extension + fake-backend tests for `token_count` / `truncated` (EMBED-05)
- [ ] A test or script asserting `full` excludes `local-embeddings` (EMBED-02)
- [ ] Typed-error tests replacing substring assertions (EMBED-03)
- [ ] `check_platform` table test (D-08)
- [ ] Coverage lcov tripwire in `ci.yml` (D-09)
- [ ] `68-HUMAN-EVIDENCE.md` template with the fields in "EMBED-10 evidence content" below

### EMBED-10 evidence content (for `68-HUMAN-EVIDENCE.md`)
Date and host (Linux x86_64, glibc version); model revision `5c38ec7c…` and the five file sizes and sha256; runtime library source (wheel filename and its sha256) and its sha256; `env | grep` showing no CI variables; the three ignored tests green; guard refusal with the variable unset; a text over 512 tokens giving `truncated == true` and `token_count` equal to a reference tokenizer's count; a text of exactly 512 and 513 tokens; cosine similarity against a reference `sentence-transformers` or Python `onnxruntime` vector for the same text; the network check over the 150-second hold (for example `strace -f -e trace=connect` or a network namespace) with a control run showing ORT does connect when the variable is unset and CI variables are cleared; `strings libonnxruntime.so.1.31.0 | grep -c mobile.events.data.microsoft.com`; the CI `Coverage` `Lines:` figure for the phase PR and the floor statement.

## Security Domain

`security_enforcement` is not set false; included.

### Applicable ASVS Categories

| ASVS Category | Applies | Standard Control |
|---------------|---------|-----------------|
| V2 Authentication / V3 Session | no | — |
| V4 Access Control | no (local library) | — |
| V5 Input Validation | yes | empty-text refusal (`InvalidInput`); window enforced by the tokenizer; typed errors, no panics |
| V6 Cryptography | yes | `sha2` for integrity; no custom primitives |
| V10 Malicious Code / V14 Config | yes | pinned size and sha256 for every model file and the runtime library; symlink and non-regular refusal; exact version pins; `cargo deny` / `cargo audit` |
| V12 Files | yes | `symlink_metadata` check, bounded read (`take(size + 1)`), absolute library path |
| Privacy (telemetry) | yes | `ORT_DISABLE_TELEMETRY=1` required before load; `with_telemetry(false)` |

### Known Threat Patterns for this stack

| Pattern | STRIDE | Standard Mitigation |
|---------|--------|---------------------|
| Tampered model or library file | Tampering | Size + sha256 against the pin before use; the hashed bytes are the loaded bytes (model files) |
| Library swapped between hash check and `dlopen` (TOCTOU) | Tampering | Not closed: the library is hashed by path then loaded by path. State in the recipe that the directory must be writable only by the service account |
| Telemetry exfiltration of model metadata and usage | Information disclosure | Unconditional guard on Linux (see D-04); evidence run checks no outbound connection |
| Symlink substitution | Tampering | `FileNotRegular` refusal |
| Resource exhaustion by a growing file | DoS | Bounded read at pin size + 1 |
| Supply chain (`paste` unmaintained, `ort` release candidate) | — | Governed register row; exact pins; `local-embeddings` stays out of `full` |
| Embedder mixing in one Sanctum collection | Integrity (of retrieval quality) | Documentation only this phase (D-07); enforcement deferred |

## Sources

### Primary (HIGH confidence)
- Repository at HEAD `6d2e05a`: `crates/paladin-llm/src/local/embedding.rs`, `tests/local_embedding_{deps,real}.rs`, `crates/paladin-llm/Cargo.toml`, root `Cargo.toml`, `crates/paladin-ports/src/output/embedding_port.rs`, `deny.toml`, `.cargo/audit.toml`, `SECURITY-EXCEPTIONS.md`, `MIGRATION.md` §12.2, `.cargo/semver-checks-allowlist.toml`, `scripts/{coverage,check-semver,check-migration-allowlist,extract-public-api}.sh`, `.github/workflows/{ci,feature-flags,release}.yml`, `docs/**`
- `gh api` for PR #68, merge commit check-runs, CI run logs (`Coverage` figures)
- Crate sources on disk: `fastembed-7.1.0`, `ort-2.0.0-rc.13`, `ort-sys-2.0.0-rc.13`, `tokenizers-0.23.2`
- `index.crates.io` sparse index for `fastembed`, `ort`, `tokenizers`
- `microsoft/onnxruntime` raw files at tags v1.22.0 … v1.31.0: `docs/Privacy.md`, `onnxruntime/core/platform/{telemetry.h,telemetry.cc,telemetry_1ds.cc,telemetry_environment.h,posix/env.cc}`, `VERSION_NUMBER`
- Official 1.31.0 artifacts downloaded and inspected: PyPI `onnxruntime-1.31.0` cp312 / cp313 `manylinux_2_28_x86_64` wheels (digests equal PyPI's published values), GitHub `onnxruntime-linux-x64-1.31.0.tgz` and `-aarch64-1.31.0.tgz`
- Local tool runs: `cargo metadata --locked`, `cargo audit --no-fetch`, `cargo deny --offline check`, `check-advisory-register.sh`, `check-version-strings.sh`, `cargo clippy`, `cargo doc`, `cargo test` (11 unit tests), `cargo semver-checks --list/--explain`, `rustc` `#[coverage(off)]` probe

### Secondary (MEDIUM confidence)
- `cargo-llvm-cov` README (default exclusions; `#[coverage(off)]` is nightly-only) via raw.githubusercontent.com

### Tertiary (LOW confidence)
- Hugging Face URL layout and model-file pins (not reachable; see A1, A2)

## Metadata

**Confidence breakdown:**
- Standard stack: HIGH. Versions come from the lock and the registry index; no package changes.
- Architecture and plan slicing: HIGH for repo facts, MEDIUM for the exact lint set (A4) and the API-baseline no-op (A5).
- Telemetry, tokenizer, Sanctum findings: HIGH. Read from source and binaries, not documentation summaries.
- Pitfalls: HIGH for 1, 2, 4, 6; MEDIUM for 3 (never run against real weights).

**Research date:** 2026-12-14
**Valid until:** 2026-12-28 for the repo-state, CI and doc-bar findings (the working branch moves); the ONNX Runtime and `fastembed` findings are stable for the pinned versions.

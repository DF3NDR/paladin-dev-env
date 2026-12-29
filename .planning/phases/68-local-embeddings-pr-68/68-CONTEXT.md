# Phase 68: Local Embeddings (PR #68) - Context

**Gathered:** 2026-12-14
**Status:** Ready for planning

<domain>
## Phase Boundary

The offline `LocalEmbeddingAdapter` (PR #68, branch `feature/local-embeddings`, cut from v0.11.0
`70657919`) is on `main` behind the off-by-default `local-embeddings` feature, merged 2026-12-03 as
`b5e7eb8`; the lockfile is consistent with the manifests and path-dependency versions equal the
workspace version (`68-EMBED01-EVIDENCE.md`, D-11). This phase hardens the landed code: every setup
failure is typed and reads as permanent, the platform scope (Linux) is stated, `token_count` and
truncation are reported, the Sanctum cross-embedder claim is verified, and a human-run
real-weights run is recorded. Requirements EMBED-01..EMBED-10.

Pins are already decided by the roadmap and not reopened: `fastembed =7.1.0`, `ort =2.0.0-rc.13`,
`sha2` 0.10, `load-dynamic`; `local-embeddings` stays out of `full`; the `paste` row returns because
`deny.toml` uses `all-features = true`. No rebase is performed: the merge already happened, and
EMBED-01 closes on re-run evidence in `68-EMBED01-EVIDENCE.md` (D-11).

**Correction (2026-12-14, plan-phase):** PR #68 is already merged (`b5e7eb8`, 2026-12-03) and the
adapter is at `HEAD` and on `main`. This is a hardening phase on the landed code; the "rebase"
sentence above is superseded by D-11.

</domain>

<decisions>
## Implementation Decisions

### Typed setup errors (EMBED-03)
- **D-01:** Setup errors surface as the typed `LocalEmbeddingError` returned directly from the
  adapter constructor (`try_new` / `try_new_with_env`). `EmbeddingError` in `paladin-ports` gains no
  new variants. The `From<LocalEmbeddingError> for EmbeddingError` flatten to `ProviderError(String)`
  stays only for the port-trait path. — **Reversibility:** costly — `LocalEmbeddingError` becomes a
  published constructor return type; changing it later is a semver break for callers.
- **D-02:** `LocalEmbeddingError` gains a documented `is_permanent()` classifier (every setup variant
  true: missing runtime library, missing model file, size or sha256 mismatch, telemetry guard,
  non-regular file). A test asserts no setup variant maps to `NetworkError` or `RateLimited`.

### Telemetry guard (EMBED-06)
- **D-03 (revised 2026-12-14 at plan-phase, owner-confirmed after the D-04 verification):** The
  `ORT_DISABLE_TELEMETRY=1` env check stays **unconditional on every platform** (refusing when
  unset). The earlier platform-conditional shape is withdrawn: the pinned ONNX Runtime 1.31.0 ships
  cross-platform 1DS telemetry that is on by default in official Linux builds, and the variable is
  the only complete opt-out. `with_telemetry(false)` is still called. The code comment, the error
  text and the setup recipe cite `docs/Privacy.md` and
  `onnxruntime/core/platform/telemetry_environment.h` at tag `v1.31.0`, and say the API switch is
  partial. Evidence: 68-RESEARCH.md §"D-04 verification".
- **D-04:** The citation is not decided on the roadmap's claim. The phase researcher verifies from
  ONNX Runtime docs/source what telemetry exists, its platform scope, and whether the env var is
  real. The citation goes into the code comment and the setup recipe. If verification contradicts
  D-03, the researcher reports it and the plan re-opens this decision rather than coding to it.

### Truncation and token_count (EMBED-05)
- **D-05:** Add `truncated: bool` to `paladin_ports::output::embedding_port::Embedding` and mark the
  struct `#[non_exhaustive]` with a constructor, so future fields are not breaking again. This is a
  **deliberate public break**: update every in-tree `Embedding` literal and doc test, add a
  `MIGRATION.md` §12.2 row and mirrored allowlist entry, run `make api-surface-update`, and add a
  CHANGELOG entry (root and `paladin-ports`). Every other embedder sets `truncated: false` (or its
  real value). — **Reversibility:** one-way — a published field and constructor on a
  `paladin-ports` type; removal is another break.
- **D-06 (amended 2026-12-14 at plan-phase, owner-confirmed):** `token_count` reports the **real,
  uncapped** pre-truncation count. `truncated` is true iff the input exceeded the 512-token window.
  `fastembed` 7.1.0 cannot expose the full encoding from its single tokenization, so the count comes
  from a **count-only second tokenization** through fastembed's public tokenizer (cloned, truncation
  and padding off). "Tokenize once" is withdrawn; the deviation is documented, and the docs state
  that the count includes special tokens. Do not silently cap.

### Sanctum cross-embedder claim (EMBED-07)
- **D-07:** Verify first. `docs/src/user-guides/memory-management.md:605` says a Sanctum snapshot
  built by one embedder is refused by another, but no `model_name` comparison was found in
  `sanctum.rs` during scouting. If verification confirms no refusal exists, **correct the docs**
  (mixing embedders is unsafe; rebuild the snapshot after any embedder or pin change). Do not add
  enforcement code in this phase.

### Platform scope (EMBED-04)
- **D-08:** The setup recipe states Linux-only (the runtime-library pin is amd64; arm64 is
  unsupported until EMBED-11). A runtime-library sha256 mismatch, or a non-Linux host, fails with a
  typed permanent error that names the platform scope. The feature is not `cfg`-gated to Linux, so
  `--all-features` CI is unaffected on any host.

### Evidence and coverage (EMBED-10)
- **D-09:** The real-ONNX path (`local_embedding_real.rs`, `#[ignore]`) is excluded from the
  `cargo llvm-cov` denominator through an explicit, documented exclusion. A person runs it with real
  weights and records a dated `68-HUMAN-EVIDENCE.md` (weights and revision, commands, vector
  sanity checks). The phase closes `human_needed` until that file exists. The treatment is stated in
  the docs, and the workspace 82 % floor is re-measured, not assumed (ADR-0006).

### Runtime library pin source (EMBED-04, owner decision 2026-12-14 at plan-phase)
- **D-10:** Re-pin the ONNX Runtime library to the **GitHub release tarball** artifact
  (`onnxruntime-linux-x64-1.31.0.tgz`, `libonnxruntime.so.1.31.0`, 29,345,384 bytes, sha256
  `469849977cb60744ea160927e1a3a0643fd4c55c0aff743251c6d293402e334e` per 68-RESEARCH.md). The current
  pin matches the PyPI `manylinux_2_28_x86_64` wheel member instead. Update the size and digest
  constants and every test that names them, and write the setup recipe around the GitHub release.
  The executor re-verifies the digest against the downloaded tarball before changing the constants.
  — **Reversibility:** costly — a published pin operators provision against.

### EMBED-01 closure (owner decision 2026-12-14 at plan-phase)
- **D-11:** PR #68 was already merged on 2026-12-03 (merge commit `b5e7eb8`). EMBED-01 closes **on
  evidence**: a verification task re-runs the lock-consistency, path-version and conflict-marker
  checks and records them. REQUIREMENTS EMBED-01, ROADMAP Phase 68 success criterion 1 and the
  `<domain>` text above are reworded to the merged reality (on `main`, lockfile consistent, path
  versions correct). No rebase, no revert.

### Claude's Discretion
- Exact names of the new constructor and the `is_permanent()` classifier's variant grouping.
- Fixing the two unresolved rustdoc links Phase 67 left at `crates/paladin-llm/src/sampling.rs:33-34`
  inside this phase, as a prerequisite for EMBED-09's `cargo doc -D warnings` bar.
- Wording of the setup recipe and the `fastembed` / `ort` pin comment (it must state the real
  reason: `ort` 2.0 has no stable release and no security-patch commitment; the MSRV reason lapsed
  with Phase 63).

</decisions>

<canonical_refs>
## Canonical References

**Downstream agents MUST read these before planning or implementing.**

### Phase scope
- `.planning/ROADMAP.md` §"Phase 68: Local Embeddings (PR #68)" — goal, success criteria, scope notes and the four discuss-phase flags
- `.planning/REQUIREMENTS.md` — EMBED-01..EMBED-10 and deferred EMBED-11..EMBED-13

### PR #68 code
- `origin/feature/local-embeddings` — three commits (`3f4962d`, `c83560b`, `976364a`); `crates/paladin-llm/src/local/embedding.rs`, `crates/paladin-llm/tests/local_embedding_deps.rs`, `crates/paladin-llm/tests/local_embedding_real.rs`, `docs/src/user-guides/memory-management.md`
- `crates/paladin-ports/src/output/embedding_port.rs` — `Embedding` and `EmbeddingError` (both currently exhaustive)

### Policy and registers
- `.planning/decisions/0064-msrv-1-94.md` — MSRV, whose lapse changes the pin rationale
- `.planning/decisions/0067-base-layer-retirement.md` — `Entity<T>` and naming rules
- `MIGRATION.md` §12.2 — deliberate-break register (D-05)
- `deny.toml` and `.cargo/audit.toml` — `paste` (RUSTSEC-2024-0436) row, `all-features = true`
- `.planning/decisions/0006-coverage-gate.md` — 82 % workspace floor (D-09)

### Docs that must list the feature (EMBED-09)
- `docs/src/api-reference/feature-flags.md`, `docs/src/getting-started/installation.md`, the `paladin-llm` feature table, `docs/src/user-guides/memory-management.md`

</canonical_refs>

<code_context>
## Existing Code Insights

### Reusable Assets
- `LocalEmbeddingError` (`#[non_exhaustive]`, `thiserror`): already has distinct variants for telemetry, file missing, not regular, size, digest, runtime path and load, model load, worker and inference.
- `LocalModelSpec::model_name()`: `local:BAAI/bge-small-en-v1.5@<40-hex revision>`.
- `try_new_with_env`: an injectable env lookup, which makes D-03 testable without touching the process environment.

### Established Patterns
- Layer-specific errors converted at boundaries with `From` (copilot-instructions).
- Phase 66 precedent: a permanent typed error that Aegis `RetryPolicy` does not retry and that `FallbackLlmAdapter` does not hop on.
- Deliberate breaks: `MIGRATION.md` §12.2 row plus allowlist entry plus `make api-surface-update`.

### Integration Points
- `paladin-ports` `Embedding` struct: every embedder and doc test constructs it.
- Root facade feature `local-embeddings` forwarding to `paladin-llm`.
- Garrison / Sanctum use of `EmbeddingPort::model_name()` (to be verified for D-07).

</code_context>

<specifics>
## Specific Ideas

No specific requirements beyond the decisions above. A trial merge of PR #68 conflicts only in
`Cargo.lock` and the two CHANGELOGs.

</specifics>

<deferred>
## Deferred Ideas

- Per-platform ONNX Runtime pins (arm64, macOS, Windows): EMBED-11.
- A second local model spec: EMBED-12.
- `EmbeddingPort` query/document asymmetry: EMBED-13.
- Enforcing embedder identity inside Sanctum snapshots (store `model_name`, refuse a mismatch): possible future phase if the verified claim is false and operators want enforcement.

### Reviewed Todos (not folded)
- The five todos `todo.match-phase` returned (setup-check output order, cargo snippets naming nonexistent features, Codecov silent upload, and similar) matched only on generic keywords and are out of scope. The Codecov one belongs to Phase 70.

</deferred>

---

*Phase: 68-Local Embeddings (PR #68)*
*Context gathered: 2026-12-14*

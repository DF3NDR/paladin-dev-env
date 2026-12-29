---
phase: 68-local-embeddings-pr-68
plan: 06
subsystem: llm
tags: [embedding, local-embeddings, typed-errors, onnx-runtime, telemetry, supply-chain]
status: complete

requires:
  - phase: 68-local-embeddings-pr-68
    provides: "68-01 Embedding::new constructor"
provides:
  - "LocalEmbeddingAdapter::try_new / try_new_with_env return Result<Self, LocalEmbeddingError> (D-01)"
  - "LocalEmbeddingError::is_permanent(): exhaustive, documented, must_use (D-02)"
  - "Distinct runtime-library variants and PlatformUnsupported (EMBED-03, D-08)"
  - "Runtime pin re-pinned to the GitHub release library, re-verified (D-10)"
  - "Cited, unconditional telemetry guard; documented check order; atomic runtime claim (D-03, D-04)"
  - "Module doc corrected: nothing enforces embedder identity (D-07, code side)"
  - "Facade re-export paladin::LocalEmbeddingError"
affects: [68-07, 68-08]

tech-stack:
  added: []
  patterns:
    - "Exhaustive classifier match with no wildcard arm (LlmError::transience shape) so a new variant forces a decision"
    - "Host injected as arguments (check_platform(os, arch)), no conditional compilation, module compiles everywhere"
    - "Process-wide claim: check, load and record under one Mutex<Option<PathBuf>>"

key-files:
  created: []
  modified:
    - crates/paladin-llm/src/local/embedding.rs
    - src/lib.rs

key-decisions:
  - "Worker (JoinError of the setup task) is the one constructor error not classified permanent, matching the plan's is_permanent truth (false for Inference and Worker); the constructor rustdoc says so"
  - "Platform check runs after the model files and before the runtime library (FA-68-06-c), so fixture-file tests need no particular host"
  - "claim_runtime keeps the earlier behaviour that the same path may be loaded again (repeat init_from + commit is a no-op) and records only on Ok"

patterns-established:
  - "Telemetry guard documents its source at every place an operator meets it: module doc, guard comment, the with_telemetry(false) call and the error text"

requirements-completed: [EMBED-03]

duration: n/a
completed: 2026-12-14
---

# Phase 68 Plan 06: Typed local-embedder errors, Linux x86_64 scope, runtime re-pin Summary

The local embedder constructor now returns a typed, permanent `LocalEmbeddingError` that names the failing artifact and cause, a non-Linux-x86_64 host is refused by name, the runtime pin is the re-verified GitHub release library, the telemetry guard is cited and unconditional, and two racing constructions can no longer load different libraries.

Tracer gate pre-approved by user (Task 1 is the tracer; execution continued straight into Tasks 2 and 3).

## Tasks and commits

| Task | Name | Commit |
|------|------|--------|
| 1 (tracer) | Typed, permanent `LocalEmbeddingError` from the constructor, re-exported by the facade | 248bb5e |
| 2 | Runtime pin is the GitHub release library; non-Linux-x86_64 host refused | 6f0fcb9 |
| 3 | Cited unconditional telemetry guard, documented order, atomic runtime claim, corrected Sanctum claim | f81fa0e |

## Runtime pin re-verification

Performed on 2026-12-14 in an empty scratchpad directory; the archive was only hashed, listed, one regular member extracted and string/ELF-inspected, never executed, loaded or built.

| Item | Value |
|------|-------|
| Tarball URL | https://github.com/microsoft/onnxruntime/releases/download/v1.31.0/onnxruntime-linux-x64-1.31.0.tgz |
| Precondition (`curl -sfIL`) | exit 0 |
| Tarball size on disk | 11,408,003 bytes |
| Tarball sha256 (computed) | cc5c72baf5ae5c8238a6841f0897227be2d02826b9cf98eaf02fdefaeeb03a57 |
| Published release digest | not checked: `gh api` and the unauthenticated API both refused in this session (GitHub access to the repository was not enabled), so there is no published `sha256:` value to compare. The computed value is recorded as measured. |
| Member | `onnxruntime-linux-x64-1.31.0/lib/libonnxruntime.so.1.31.0` (regular file; `libonnxruntime.so.1` and `libonnxruntime.so` are symlinks) |
| Member size | 29345384 bytes (matches D-10) |
| Member sha256 | 469849977cb60744ea160927e1a3a0643fd4c55c0aff743251c6d293402e334e (matches D-10) |
| glibc floor (`objdump -T`, highest `GLIBC_*` symbol version) | GLIBC_2.28 |
| `ORT_DISABLE_TELEMETRY` string in the library | present (1 match) |

Both D-10 constants matched the freshly downloaded member before any constant changed. The old PyPI-wheel constants (29,352,200 bytes) are gone from the tree. The constant's doc states the glibc floor as measured (2.28, which confirms RESEARCH assumption A7).

## Variant names

Final `LocalEmbeddingError` (`#[non_exhaustive]`, thiserror), for plan 68-08's errors table. `is_permanent()` is true for every setup variant and false for the last two.

| Variant | Cause | Permanent |
|---------|-------|-----------|
| `TelemetryNotDisabled { found }` | `ORT_DISABLE_TELEMETRY` is not exactly `1` | yes |
| `FileMissing { path }` | pinned model file not on disk | yes |
| `FileNotRegular { path }` | model file or library is a symlink / not a regular file | yes |
| `FileSize { path, pinned, actual }` | model file wrong size | yes |
| `FileDigest { path, pinned, actual }` | model file wrong sha256 | yes |
| `FileUnreadable { path, reason }` | OS read error (classified permanent per D-02) | yes |
| `RuntimeLibraryMissing { path }` | pinned ONNX Runtime library not on disk | yes |
| `RuntimeLibrarySize { path, pinned, actual, artifact }` | library wrong size; names `onnxruntime-linux-x64-<version>.tgz` | yes |
| `RuntimeLibraryDigest { path, pinned, actual, artifact }` | library wrong sha256; names the artifact | yes |
| `PlatformUnsupported { os, arch }` | host is not Linux x86_64 | yes |
| `RuntimePath { path, reason }` | relative library path, or a different library already loaded in this process | yes |
| `RuntimeLoad { path, reason }` | `ort::init_from` refused the verified library | yes |
| `ModelLoad(String)` | model could not be built from the verified bytes | yes |
| `Inference(String)` | one inference call failed | no |
| `Worker(String)` | blocking task failed to join, or a lock was poisoned | no |

The `From<LocalEmbeddingError> for EmbeddingError` flatten to `ProviderError(String)` is unchanged and only used on the `EmbeddingPort` path; `EmbeddingError` in paladin-ports gained no variant. The check order (documented in `try_new_with_env`'s rustdoc and tested): telemetry guard, five model files in spec order, platform, runtime library (absolute path, presence, size, digest), then runtime claim / `ort::init_from` / model build.

## Verification

- `cargo test -p paladin-llm --features local-embeddings --lib local::embedding --locked`: 25 passed (new: `every_setup_variant_is_permanent_and_never_transient_on_the_port`, `runtime_pin_is_the_github_release_library`, `platform_scope_is_linux_x86_64_only`, `platform_check_sits_after_the_files_and_before_the_library`, `runtime_refusals_name_the_artifact_and_the_scope`, `runtime_library_checks_map_to_their_own_variants`, `model_file_size_boundaries_name_the_actual_size`, `an_empty_model_directory_names_the_first_pinned_file`, `telemetry_guard_is_cited_and_unconditional`, `setup_faults_report_in_documented_order`, `runtime_claim_first_path_wins`, `runtime_claim_failed_load_claims_nothing`, `runtime_claim_holds_under_a_race`, `the_module_has_no_conditional_compilation_on_the_host`).
- `cargo fmt --all --check` clean; `cargo clippy -p paladin-llm --all-targets --all-features --locked -- -D warnings` exit 0; `RUSTDOCFLAGS="-D warnings" cargo doc -p paladin-llm --all-features --no-deps --locked` exit 0.
- `cargo check -p paladin-ai --features local-embeddings --locked` and `cargo test -p paladin-llm --features local-embeddings --test local_embedding_real --no-run --locked` build; `make api-surface` reports unchanged (4346 items).
- Acceptance greps: no `Result<Self, EmbeddingError>`, no wildcard arm in `is_permanent`, `LOADED_RUNTIME` and `29_352_200` absent, `target_os` absent, citations present at least 3 times each.
- Not run: the `#[ignore]`d real-weights tests (they need the model files and the library placed on disk, and `huggingface.co` is blocked); `make security` (no dependency change in this plan).

## Deviations from Plan

None - plan executed as written. Two notes that are not deviations:

- The published release digest could not be fetched (GitHub API access refused in this session); the plan allows recording "no published digest" and the pin was still verified by size and sha256 of the extracted member against D-10.
- `LocalEmbeddingError::Worker` returned by the constructor is not classified permanent (the plan's `is_permanent` truth); the constructor `# Errors` doc states this rather than claiming every constructor error is permanent.

## Requirements

- **EMBED-03**: marked complete in REQUIREMENTS.md; this plan alone delivers it as worded (each setup failure is a distinct typed error that reads as permanent).
- **EMBED-04, EMBED-06, EMBED-07**: left Pending. The code side is done here (platform scope refusal, cited guard, corrected module doc), but each also needs plan 68-08's docs (setup recipe, guard docs, user-guide Sanctum paragraph); the phase verifier settles them.

## Known Stubs

None.

## Threat Flags

None beyond the plan's register. Mitigations applied: T-68-08 (pin re-verified, mismatch names the artifact, pin test), T-68-09 (guard unconditional, cited, host-independence source test), T-68-10 (`claim_runtime` under one lock, eight-thread test), T-68-11 (`is_permanent` test forbids `NetworkError` / `RateLimited`), T-68-SC (tarball only hashed and inspected). Residual T-68-12 (library hashed by path then loaded by path, TOCTOU) cannot be closed in code because `ort::init_from` takes a path; plan 68-08's recipe must require a directory writable only by the service account.

## Issues Encountered

None. Documentation outside this plan's `files_modified` still carries the old claims and is left for plan 68-08: `docs/src/user-guides/memory-management.md` (the "A Sanctum snapshot built by one embedder is refused by another" paragraph and a `try_new(...).await?` example), and any doc quoting the old runtime size.

## Self-Check: PASSED

Commits 248bb5e, 6f0fcb9, f81fa0e present on HEAD; both `files_modified` files changed; no file under `crates/paladin-memory/` or `crates/paladin-core/` touched.

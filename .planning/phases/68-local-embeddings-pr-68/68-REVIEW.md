---
phase: 68-local-embeddings-pr-68
reviewed: 2026-12-15T02:30:00Z
depth: standard
files_reviewed: 37
files_reviewed_list:
  - crates/paladin-llm/src/local/embedding.rs
  - crates/paladin-ports/src/output/embedding_port.rs
  - crates/paladin-llm/src/openai/embedding.rs
  - crates/paladin-llm/tests/local_embedding_real.rs
  - tests/local_embeddings_feature_guard.rs
  - tests/unit/embedding_port_tests.rs
  - src/lib.rs
  - crates/paladin-llm/src/lib.rs
  - crates/paladin-llm/src/sampling.rs
  - crates/paladin-ports/src/output/spend_scope.rs
  - crates/paladin-memory/src/services/memory_extraction_service.rs
  - crates/paladin-memory/src/services/rag_retrieval_service.rs
  - crates/paladin-memory/src/vault/semantic.rs
  - crates/paladin-battalion/src/grove_service.rs
  - crates/doc-examples/src/sanctum_vector_memory.rs
  - src/application/services/paladin/paladin_builder.rs
  - src/application/services/paladin/paladin_execution_service.rs
  - examples/sanctum_rag_retrieval.rs
  - tests/integration/rag_commissary_test.rs
  - tests/integration/rag_integration_tests.rs
  - .github/workflows/ci.yml
  - scripts/coverage.sh
  - Cargo.toml
  - crates/paladin-llm/Cargo.toml
  - crates/paladin-ports/Cargo.toml
  - .cargo/semver-checks-allowlist.toml
  - MIGRATION.md
  - SECURITY-EXCEPTIONS.md
  - CHANGELOG.md
  - crates/paladin-llm/CHANGELOG.md
  - crates/paladin-ports/CHANGELOG.md
  - crates/paladin-llm/README.md
  - docs/src/user-guides/memory-management.md
  - docs/src/api-reference/feature-flags.md
  - docs/src/architecture/crate-map.md
  - docs/src/contributing/testing-guide.md
  - docs/src/getting-started/installation.md
findings:
  critical: 0
  warning: 5
  info: 5
  total: 10
status: issues_found
---

# Phase 68: Code Review Report

**Reviewed:** 2026-12-15T02:30:00Z
**Depth:** standard
**Files Reviewed:** 37
**Status:** issues_found

## Summary

Phase 68 hardens the offline local embedder (typed `LocalEmbeddingError`, GitHub-release runtime pin, Linux x86_64 platform refusal, real token counts and `truncated`, atomic runtime claim), adds `Embedding::new` and `#[non_exhaustive]`, takes `local-embeddings` out of `full`, and adds a coverage tripwire. The mechanical migration of every `Embedding { .. }` struct literal to `Embedding::new(..)` is complete: no struct literal remains in the workspace outside `paladin-ports`. The error taxonomy is exhaustive with no wildcard arm. Token counting is sound against the fastembed 7.1.0 source (the clone keeps the model's tokenizer but drops truncation and padding, and `encode(text, true)` counts `[CLS]` and `[SEP]`). The `truncated` comparison matches `fastembed`'s effective window for the bge-small spec, because `tokenizer_config.json` carries a `model_max_length` far above 512.

External checks I ran:

- The `onnxruntime-linux-x64-1.31.0.tgz` release asset downloaded from GitHub has the sha256 the guide gives (`cc5c72ba...3a57`).
- Its `lib/libonnxruntime.so.1.31.0` member is a regular file of 29,345,384 bytes with sha256 `46984997...334e`. Both match `LOCAL_BGE_SMALL_SPEC.runtime`, and the guide's `tar --strip-components=2` recipe extracts it correctly.
- The five Hugging Face model pins could not be checked because `huggingface.co` is blocked from this environment. They remain unverified until the human real-weights run is recorded, as the guide already says.

No critical defects were found. Five warnings concern integrity and privacy guarantees that the module documentation states more strongly than the code delivers.

## Warnings

### WR-01: The outcome of loading the runtime library is discarded, so the "verified path" can silently not be the loaded library

**File:** `crates/paladin-llm/src/local/embedding.rs:678-692`
**Issue:** `ort::init_from(path)` ends in `load_dynamic::init`, which uses `G_ORT_LIB.get_or_try_init`. The first library loaded in the process wins and later paths are silently ignored. `ort` populates that slot from `ORT_DYLIB_PATH` or the bare name `libonnxruntime.so` the first time any `ort` API is used (`setup_api` in `ort-2.0.0-rc.13/src/lib.rs`). If other code in the process used `ort` first (another `fastembed` or `ort` user, or a prior `TextEmbedding` built elsewhere), then:

- `init_from(verified_path)` returns `Ok`.
- `claim_runtime` records the verified path as the process library.
- The library actually in use is an unverified one found through `ORT_DYLIB_PATH` or the loader search path.

This contradicts the module claims "loaded with `ort::init_from(<verified path>)`" and "the loader-path environment variable is never consulted" (lines 14-15). The one signal `ort` exposes, `EnvironmentBuilder::commit()` returning `false` when an environment was already configured, is explicitly thrown away as `_first_commit` (line 690).
**Fix:** When no path has been recorded yet, treat `commit() == false` as "ONNX Runtime was initialised before this adapter" and refuse, for example with `RuntimePath { reason: "ONNX Runtime was already initialised in this process by other code" }`. The same-path repeat case is unaffected, because `recorded` is already `Some` there.

```rust
let first = builder.with_telemetry(false).commit();
if !first && !already_recorded {
    return Err(LocalEmbeddingError::RuntimePath {
        path: config.runtime_path.display().to_string(),
        reason: "ONNX Runtime was initialised before this adapter; the verified library is not the one in use".into(),
    });
}
```

`claim_runtime` would need to pass "is this the first claim" into the closure.

### WR-02: Time-of-check/time-of-use gap between hashing the library and `dlopen` is not mentioned in the code docs

**File:** `crates/paladin-llm/src/local/embedding.rs:501-558` (hash), `:678-684` (load), module doc `:10-15`
**Issue:** Model files are hashed and the same bytes are handed to `fastembed`. The runtime library is hashed through one file handle and then loaded by path through a second open (`dlopen`). Anyone able to write to the directory between the two steps can swap in a different library, which then runs as native code in the process. The user guide documents this (memory-management.md lines 681-685), but the module documentation, which says "Checks every file before use" and "the very bytes that were hashed are the bytes handed to `fastembed`", never says the library is the exception. The result is native-code execution, so the weaker guarantee should be stated where the stronger claim is made.
**Fix:** At minimum, add a "Known limitation" paragraph to the module docs and to `LocalEmbeddingConfig::runtime_path` that mirrors the guide. Better, since the adapter is Linux-only, keep the hashed `File` open and pass `/proc/self/fd/<fd>` to `ort::init_from`, so the loaded inode is the hashed inode. Check that the sibling `libonnxruntime_providers_shared.so` (present next to the library in the release tgz and unverified) still resolves under that path. If it does not, document the limitation instead.

### WR-03: `try_new_with_env` is a public way to defeat the telemetry guard and to supply arbitrary pins

**File:** `crates/paladin-llm/src/local/embedding.rs:872-886` (reachable through the `LocalEmbeddingAdapter` re-export in `src/lib.rs:190-193`)
**Issue:** The guard exists to ensure the real process environment holds `ORT_DISABLE_TELEMETRY=1`, because that is what ONNX Runtime reads. `try_new_with_env` accepts any caller-supplied `lookup`, so `|_| Some("1".into())` passes the guard while the real variable is unset and the vendor telemetry uploader runs. The `spec: &'static LocalModelSpec` argument likewise lets a caller supply its own digests (all `LocalModelSpec` fields are `pub`), so the "pinned" files and library are pinned only by the caller. This is a test seam (the unit tests need it) exposed as a stable public API of an optional privacy and integrity component.
**Fix:** Make the seam non-public (`pub(crate)`, or `#[doc(hidden)]` plus a `cfg(test)`/`testing` feature gate). If a public spec-taking constructor is intended, have `check_telemetry_disabled` always consult the real environment as well as the injected lookup. The lookup then only widens what tests can simulate and never relaxes the real check.

### WR-04: `Worker` and a poisoned lock are classified "not permanent", but a poisoned lock never recovers

**File:** `crates/paladin-llm/src/local/embedding.rs:369` (classification), `:634-636` (`claim_runtime` lock), `:748-750` (`run_sorted` lock), docs `:849-850`
**Issue:** `Worker` is documented as "the one constructor error that is not classified permanent", meaning the blocking task failed to join. The same variant is also returned when `RUNTIME_CLAIM` or the backend `Mutex` is poisoned. A poisoned `std::sync::Mutex` stays poisoned, so every later call fails the same way, and a retry loop that trusts `is_permanent() == false` retries forever.

- If `ort::init_from` (or anything inside the `load` closure, which runs under the global lock) panics, it poisons `RUNTIME_CLAIM` for the life of the process, and every later adapter construction fails with `Worker`.
- If `fastembed` panics on a blocking thread while holding the backend lock, that adapter is permanently dead while reporting a non-permanent error.

The recorded state (`Option<PathBuf>`) is always consistent, so the poison carries no information.
**Fix:** Recover the claim lock with `slot.lock().unwrap_or_else(std::sync::PoisonError::into_inner)`. For the backend lock, either do the same or add a distinct permanent variant (for example `Poisoned`) and map it to `true` in `is_permanent`. Update the `try_new` doc accordingly.

### WR-05: The feature-guard test cannot see weak dependency features or another crate's aggregate feature

**File:** `tests/local_embeddings_feature_guard.rs:68-97` (`closure`, `assert_excludes_local`)
**Issue:** The module doc promises a future feature that lists `local-embeddings` "directly or through another feature" is caught. The closure only expands entries that name a feature of the same package. Entries with a `/` are terminal and compared against exactly `"paladin-llm/local-embeddings"`. Two regressions pass silently:

- `full` listing the weak form `"paladin-llm?/local-embeddings"` (or `"paladin-llm/local-embeddings"` spelled through any other prefix form).
- A new aggregate in `paladin-llm` (say `all-adapters = ["local-embeddings", ...]`) that `paladin-ai`'s `full` enables as `"paladin-llm/all-adapters"`. The `paladin-llm` default is checked, but its other features are never expanded from the facade.

**Fix:** Normalise `?/` to `/`. When an entry is `<dep>/<feature>` and `<dep>` is a workspace package, recurse into that package's feature table. Add a positive control for the cross-package walk, the way `closure_walk_is_not_vacuous` does for the single-package walk.

## Info

### IN-01: Runtime-library refusals name the pin's file name, not the path the operator supplied

**File:** `crates/paladin-llm/src/local/embedding.rs:505`, `:512-517`, `:519-523`
**Issue:** `verify_runtime_library` sets `shown = pin.file` and uses it for every error, including `RuntimeLibraryMissing`, `FileNotRegular` and `FileUnreadable`. If the operator passes `/opt/ort/libonnxruntime.so` (the usual symlink name), the message says `libonnxruntime.so.1.31.0 is missing` or `... is a symlink`, which is a file the operator never named. The relative-path error alone uses the real path. The `FileNotRegular` and `FileUnreadable` variants are also model-file variants, which the module comment (lines 499-500) says the `Runtime*` variants are meant to avoid.
**Fix:** Put `path.display().to_string()` into the library variants. Map `FileNotRegular` and `FileUnreadable` to `Runtime*` or `RuntimePath` variants so the variant alone identifies the library, as the comment promises.

### IN-02: The testing guide counts three real-weights tests, but there are five

**File:** `docs/src/contributing/testing-guide.md:560`
**Issue:** "The three real-weights tests in `crates/paladin-llm/tests/local_embedding_real.rs`". The file has five `#[ignore]` tests: `real_vectors_are_384_unit_and_stable`, `related_text_outranks_unrelated`, `holds_the_runtime_for_150_seconds`, `token_count_and_truncation_on_real_weights` and `dump_vectors_for_reference_comparison`.
**Fix:** Say "the real-weights tests" or "the five".

### IN-03: The `EmbeddingPort` trait documentation is one physical line with literal `\n///` text

**File:** `crates/paladin-ports/src/output/embedding_port.rs:442`
**Issue:** This predates the phase (the baseline has the same line), but the phase edited the "Custom Implementation Example" inside it. The whole doc block is a single `///` line holding the characters `\n///`, so rustdoc renders it as one paragraph. None of its examples are compiled as doctests, including the one edited here, which contradicts the "all public APIs need doc tests" rule.
**Fix:** Replace the line with real multi-line `///` documentation so the examples compile and run.

### IN-04: The local adapter and the OpenAI adapter disagree on empty input

**File:** `crates/paladin-llm/src/local/embedding.rs:895-902` and `crates/paladin-llm/src/openai/embedding.rs:187-190`
**Issue:** The local adapter returns `Ok(vec![])` for `embed_batch(&[])` and rejects whitespace-only strings (`trim().is_empty()`). The OpenAI adapter returns `InvalidInput("Batch cannot be empty")` for an empty batch and accepts whitespace-only strings (`is_empty()` only). The port's contract does not say which is right, so the same caller code behaves differently per provider.
**Fix:** Pick one behaviour, document it on `EmbeddingPort::embed_batch`, and add a shared contract test.

### IN-05: A non-Unicode `ORT_DISABLE_TELEMETRY` is reported as `unset`

**File:** `crates/paladin-llm/src/local/embedding.rs:852-854`
**Issue:** `std::env::var(name).ok()` maps `VarError::NotUnicode` to `None`, so the error says `found unset` when the variable is set to a non-UTF-8 value. This is only a misleading message (the guard still refuses), but it sends the operator looking for a missing variable.
**Fix:** Use `std::env::var_os(name).map(|v| v.to_string_lossy().into_owned())` so the real value appears in the message.

---

_Reviewed: 2026-12-15T02:30:00Z_
_Reviewer: Claude (gsd-code-reviewer)_
_Depth: standard_

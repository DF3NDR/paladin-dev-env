---
phase: 68-local-embeddings-pr-68
plan: 08
subsystem: docs
tags: [embedding, local-embeddings, documentation, setup-recipe, telemetry, sanctum, supply-chain]
status: complete

requires:
  - phase: 68-local-embeddings-pr-68
    provides: "68-06 typed LocalEmbeddingError, Linux x86_64 scope, re-verified GitHub-release runtime pin; 68-07 token_count and truncated on every local embedding"
provides:
  - "docs/src/user-guides/memory-management.md `### Local embedder (offline)` rewritten: Platform scope, Setup recipe (runtime library, model files, verify and place), Telemetry, When setup fails, Token count and truncation, Embedder identity and Sanctum, Running the real-weights tests"
  - "False 'a Sanctum snapshot built by one embedder is refused by another' statement removed (D-07)"
affects: [68-09]

tech-stack:
  added: []
  patterns:
    - "Stage on the same filesystem, verify all digests with one sha256sum -c manifest, then atomic mv into the final directory"

key-files:
  created: []
  modified:
    - docs/src/user-guides/memory-management.md

key-decisions:
  - "The recipe states the TOCTOU honestly: the library is hashed by path and loaded by path (ort::init_from takes a path), so the directory must be writable only by the service account; code cannot close it"
  - "The Hugging Face URL form and the five model-file pins are flagged on the page as unverified from the build sandbox until the recorded real-weights run"
  - "The page says ONNX Runtime itself reads true/yes/on/y but the adapter accepts exactly 1"

patterns-established:
  - "Docs quote pinned digests verbatim from LOCAL_BGE_SMALL_SPEC; a loop over every sha256 in the spec asserts each appears on the page"

requirements-completed: [EMBED-06, EMBED-07]

duration: n/a
completed: 2026-12-15
---

# Phase 68 Plan 08: Linux x86_64 setup recipe, telemetry citation and corrected Sanctum claim Summary

The offline-embedder user-guide section now gives an operator a complete, verifiable placement procedure (GitHub-release runtime library plus five pinned model files, staged, verified with `sha256sum -c`, then renamed into a directory only the service account can write), states the Linux x86_64 and glibc 2.28 scope, cites the telemetry requirement, maps every setup failure to its `LocalEmbeddingError` variant, explains `token_count` and `truncated`, and no longer claims that Sanctum refuses a snapshot built by another embedder.

Tracer gate pre-approved by user (Task 1 is the tracer; execution continued straight into Task 2 without a checkpoint).

## Tasks and commits

| Task | Name | Commit |
|------|------|--------|
| 1 (tracer) | Platform scope, runtime-library recipe step, telemetry citation | 7898f1d |
| 2 | Model files, verify-and-place, errors table, token semantics, corrected Sanctum paragraph, real-weights command | 5cc906c |

The plan said Task 1 would not commit and Task 2 would commit both; two commits were made instead so the tracer is its own atomic commit, as the orchestrator's per-task commit rule asks. Both touch only `docs/src/user-guides/memory-management.md`.

## What the page now says

- **Platform scope** (`#### Platform scope`): Linux x86_64 only, glibc 2.28 or newer (68-06's measured floor); arm64, macOS and Windows are refused at construction with `PlatformUnsupported`; the feature still compiles on every host.
- **Setup recipe** (`#### Setup recipe`): step 1 downloads `https://github.com/microsoft/onnxruntime/releases/download/v1.31.0/onnxruntime-linux-x64-1.31.0.tgz`, checks the tarball sha256 `cc5c72ba...3a57` (68-06 re-verification), extracts only the regular member `libonnxruntime.so.1.31.0` (not the symlinks), checks size 29345384 and sha256 `46984997...334e`; a library from another source (PyPI wheel included) is refused with `RuntimeLibraryDigest`. Step 2 lists the five model files at revision `5c38ec7c...267a` with size and sha256 copied from `LOCAL_BGE_SMALL_SPEC` and the `huggingface.co/.../resolve/<revision>/<path>` download loop, flagged as not verifiable from the build sandbox. Step 3 is one six-line `SHA256SUMS` manifest, `sha256sum -c`, then `mv` into `$DIR`; partial copies are refused with size/digest errors; `$DIR` writable only by the service account because the library is hashed then loaded by path; symlinks refused with `FileNotRegular`.
- **Telemetry**: `export ORT_DISABLE_TELEMETRY=1` before the process starts; ONNX Runtime 1.29+ telemetry on by default on Linux; API switch is partial; adapter accepts exactly `1`; CI variables silence ONNX Runtime telemetry so a quiet CI run proves nothing; links to `docs/Privacy.md` and `onnxruntime/core/platform/telemetry_environment.h` at tag `v1.31.0`.
- **When setup fails**: 13-row table, cause to variant to fix; every setup variant permanent (`is_permanent()`), `Inference` and `Worker` named as the two that are not; port path reports `EmbeddingError::ProviderError`, never `NetworkError` or `RateLimited`; check order stated.
- **Token count and truncation**: real, uncapped count including special tokens from a second count-only tokenization; `truncated` true when the count exceeds 512, only the first 512 tokens embedded.
- **Embedder identity and Sanctum**: identity string `local:BAAI/bge-small-en-v1.5@<revision>` differs per embedder and revision; Sanctum checks vector dimension only; another 384-dimension embedder or revision is accepted into the same collection and gives meaningless similarities; nothing enforces it; rebuild after any change.
- The `rust,ignore` example now notes `try_new` returns `LocalEmbeddingError` and shows `error.is_permanent()`.
- **Real-weights tests**: the command with `ORT_DISABLE_TELEMETRY=1`, `PALADIN_LOCAL_EMBEDDER_DIR`, `PALADIN_LOCAL_ORT_PATH`.

## Verification

- Every `sha256` in `LOCAL_BGE_SMALL_SPEC` (five model files and the runtime library) appears on the page (shell loop over the code constants).
- `grep -rn 'refused by another' docs crates --include=*.md --include=*.rs` prints nothing.
- `#### Platform scope`, `#### Setup recipe`, `#### When setup fails`, `#### Token count and truncation`, `#### Telemetry` each occur once; `sha256sum -c` occurs 3 times, `mv ` once.
- The three bash blocks of the recipe pass `bash -n`.
- `make check-doc-config check-doc-models check-version-strings` exit 0.
- Anchor `#local-embedder-offline` (heading text unchanged): present at `memory-management.md:563`; it is linked from `docs/src/api-reference/feature-flags.md` and `docs/src/getting-started/installation.md`; no `crates/*/README.md` links it.
- Not run: the recipe itself (no network to huggingface.co, and the recipe writes under `/var/lib`), and the ignored real-weights tests.

## Deviations from Plan

None - plan executed as written, apart from the two-commit split noted above.

## Requirements

- **EMBED-06** marked complete: the guard is kept with a cited source in code (68-06) and the page now carries the citation and the mandatory-variable instruction.
- **EMBED-07** marked complete: the claim was verified against the code (RESEARCH D-07 verification), the code doc was corrected in 68-06 and the user-guide statement is corrected here.
- **EMBED-04 left Pending.** The recipe and the Linux-only scope are written, but "an operator can place the files by following" it is demonstrated only once the recorded real-weights run (68-09) confirms the Hugging Face URL form and the five model-file pins, which could not be checked from this sandbox. The phase verifier settles it.

## Known Stubs

None.

## Threat Flags

None beyond the plan's register. Mitigations applied: T-68-16 (exact release URL, tarball and library digests, `sha256sum -c` before placement, foreign library named as refused), T-68-17 (stage, verify, atomic `mv`, directory writable only by the service account, no symlinks), T-68-18 (mandatory `ORT_DISABLE_TELEMETRY=1` with citations and the CI warning), T-68-19 (page states nothing enforces identity and collections must be rebuilt; enforcement stays deferred).

## Flagged assumptions carried forward

- FA-68-08-a: no edge truth authored for EMBED-07; covered by the D-07 truth.
- FA-68-08-b: the Hugging Face URL form and the five model-file pins are unverified from the sandbox; the page says so and plan 68-09's human run confirms or corrects them.
- The recipe's tarball digest is the value computed in 68-06 (no published release digest was available to compare).

## Self-Check: PASSED

Commits 7898f1d and 5cc906c present on HEAD; only `docs/src/user-guides/memory-management.md` changed in both.

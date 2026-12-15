---
phase: 68-local-embeddings-pr-68
verified: 2026-12-15T03:00:00Z
status: human_needed
score: 7/10 requirements fully verified (EMBED-01, 03, 06, 07, 08, 09 plus the code half of 02/04/05); EMBED-10 and the real-weights halves of EMBED-02/04/05 await a human run
behavior_unverified: 3
re_verification: null
gaps: []
behavior_unverified_items:
  - truth: "EMBED-05: token_count is the real uncapped pre-truncation count and truncated is true exactly above 512 tokens (on the real tokenizer)"
    test: "Run the five #[ignore] tests in crates/paladin-llm/tests/local_embedding_real.rs with real weights; compare token_count with the reference `tokenizers` count (runbook step 5)"
    expected: "token_count equals the reference count with special tokens; an input of 512 tokens is not truncated, 513 is; `a` is one bge-small token (FA-68-07-b, FA-68-07-c)"
    why_human: "Unit tests use a fake backend; the real tokenizer.json and fastembed's 512 window are only reachable with weights from huggingface.co, which is blocked here"
  - truth: "EMBED-02: a developer can embed text offline on real weights (vectors 384-dim, unit norm, related text outranks unrelated)"
    test: "Runbook steps 1 to 6 on a networked Linux x86_64 host"
    expected: "Five ignored tests pass; cosine similarity agrees with sentence-transformers at revision 5c38ec7c..."
    why_human: "The real ONNX path never runs in CI or here; only the hermetic path (fake backend, fixture files) was exercised"
  - truth: "EMBED-04: the documented setup recipe provisions a directory the adapter accepts"
    test: "Follow memory-management.md 'Local embedder (offline)' steps 1 to 3 verbatim, then run try_new (runbook step 1)"
    expected: "All five Hugging Face size and sha256 pins and the URL form match; the manifest check passes; try_new succeeds"
    why_human: "The five model-file pins and the Hugging Face URL form are unverified (huggingface.co blocked); the guide itself says so. The runtime tarball and library digests were verified externally by the reviewer (68-REVIEW.md header)"
human_verification:
  - test: "EMBED-10: produce 68-HUMAN-EVIDENCE.md by following 68-HUMAN-RUNBOOK.md (eleven steps)"
    expected: "A dated evidence file with the real-weights run output, host facts, outbound-connection check, telemetry strings, and the phase PR's Coverage Lines: figure against the 82 % floor"
    why_human: "Roadmap criterion 5 requires a human-run real-weights run recorded as evidence. The file does not exist (checked)"
  - test: "Coverage figure for the phase PR"
    expected: "CI 'Coverage' job Lines: at or above 82 %"
    why_human: "cargo-llvm-cov, Redis and RustFS are absent here; no figure was measured by any executor (68-09-SUMMARY says so)"
---

# Phase 68: Local Embeddings (PR #68) Verification Report

**Phase Goal:** A developer can embed text offline with the local ONNX embedder behind an off-by-default feature, on the settled dependency graph, with every setup failure typed as permanent and the platform scope stated.
**Verified:** 2026-12-15
**Status:** human_needed
**Re-verification:** No, initial verification

## Goal Achievement

Everything that can be checked without real weights is present, substantive and wired, and the checks I re-ran pass. The remaining items are the real-weights run (EMBED-10) and the facts that run settles (Hugging Face pins, real tokenizer behaviour). None of the must-haves I could test failed, so there are no gaps.

### Observable Truths (ROADMAP success criteria)

| # | Truth | Status | Evidence |
|---|-------|--------|----------|
| 1 | Adapter on `main` since `b5e7eb8`, lock consistent, path deps at workspace version, recorded in `68-EMBED01-EVIDENCE.md`; embeds offline behind `local-embeddings`, off by default, not in `full` | VERIFIED (code and evidence); real offline embedding is PRESENT_BEHAVIOR_UNVERIFIED | Evidence file has six dated checks (merge ancestry, `cargo metadata --locked`, 45 versioned path deps = 0.11.1, no conflict markers). I did not re-run `git merge-base`. Feature: `crates/paladin-llm/Cargo.toml:36` (`local-embeddings = ["dep:fastembed","dep:ort","dep:sha2"]`), absent from paladin-llm `default = ["openai","mock"]`, root `default` (Cargo.toml:526) and root `full` (Cargo.toml:601). Re-ran `cargo test --test local_embeddings_feature_guard`: 4 passed, including the non-vacuity control. `cargo test -p paladin-llm --features local-embeddings --test local_embedding_deps`: passed (no HTTP or hub client in the tree). |
| 2 | Each setup failure (missing runtime library, missing model file, size or sha256 mismatch, telemetry guard) is its own typed error that reads as permanent; telemetry guard kept with a cited source or relaxed | VERIFIED | `LocalEmbeddingError` variants: `RuntimeLibraryMissing`, `FileMissing`, `FileSize`/`RuntimeLibrarySize`, `FileDigest`/`RuntimeLibraryDigest`, `TelemetryNotDisabled`, plus `FileNotRegular`, `PlatformUnsupported`, `RuntimePath`, `RuntimeLoad`, `ModelLoad`. `is_permanent()` (embedding.rs:350) is an exhaustive match with no wildcard: all setup variants true, `Inference` and `Worker` false. Conversion to the port is `ProviderError`, never `NetworkError` or `RateLimited` (embedding.rs:374). Guard is unconditional, accepts exactly `1`, and cites `docs/Privacy.md` and `telemetry_environment.h` at tag v1.31.0 (embedding.rs:389-407, module doc, memory-management.md "Telemetry"). I could not independently fetch the cited ONNX Runtime files. 30 `local::embedding` unit tests re-run: pass. |
| 3 | Documented setup recipe, Linux-only scope stated; passes `--all-features` clippy and `cargo doc -D warnings`; `feature-flags.md`, `installation.md`, `paladin-llm` feature table list it | VERIFIED for presence, correctness of the recipe's model-file pins UNCERTAIN | Recipe in `docs/src/user-guides/memory-management.md` (stage, verify with `sha256sum -c`, then move). `check_platform` refuses non-Linux-x86_64 (embedding.rs:486). I re-ran `cargo clippy -p paladin-llm -p paladin-ports --all-targets --all-features -D warnings` (clean) and `RUSTDOCFLAGS=-D warnings cargo doc -p paladin-llm -p paladin-ports --all-features --no-deps` (clean). The feature is listed in `feature-flags.md:34,86,127`, `installation.md:95,127,134`, `crates/paladin-llm/README.md:124` and `crate-map.md:170,262`. The runtime tarball and library digests were externally verified by the code review; the five Hugging Face pins and URL form are unverified and the guide says so. |
| 4 | Embedder reports `token_count` and signals truncation at 512 tokens; Sanctum cross-embedder claim verified against the code and code or docs corrected | VERIFIED for code and docs; behavior on the real tokenizer PRESENT_BEHAVIOR_UNVERIFIED | `Embedding` has `token_count: Option<u32>` and `truncated: bool` (`#[serde(default)]`, `#[non_exhaustive]`, `Embedding::new`/`with_token_count`/`with_truncated`), embedding_port.rs:351-371. `embed_many` sets `token_count` to the uncapped count and `truncated` to `raw_count > max_length` (embedding.rs:918-919); the count comes from a clone of the model's tokenizer with truncation and padding off (embedding.rs:716-726). Tests cover the 512 boundary on a fake backend. Sanctum: no `model_name` use in `crates/paladin-memory/src/sanctum/` (grep empty); the false "refused by another embedder" text is gone from `docs`, `crates` and `src` (grep empty); memory-management.md "Embedder identity and Sanctum" and the module doc now say nothing enforces it. No enforcement code was added, as D-07 decided. |
| 5 | New dependency set passes `make security` (`paste` row with `tokenizers` provenance, pin comment states the real reason); human-run real-weights run recorded as evidence with coverage treatment stated | Split: security and coverage treatment VERIFIED; human-run evidence NOT PRESENT (human_needed) | `deny.toml:135` carries the `paste` row with tokenizers/fastembed provenance; `crates/paladin-llm/Cargo.toml:60-67` states "no stable 2.x line" and that the MSRV reason lapsed. I re-ran `./scripts/check-advisory-register.sh` (13 rows consistent) and `cargo deny --offline check bans licenses sources` (ok). The full `make security` including the advisory fetch is the 68-09 result (green), not re-run here. Coverage treatment: tripwire in `.github/workflows/ci.yml` (~line 1586-1598) fails the job if `lcov.info` names `paladin-llm/src/local/`, `scripts/coverage.sh` explains why the feature is not in the list, testing-guide.md states it. `68-HUMAN-EVIDENCE.md` does not exist; `68-HUMAN-RUNBOOK.md` exists and contains the eleven steps. |

**Score:** 3 criteria fully VERIFIED (2, plus the non-evidence halves of 5 and 1's lock/feature parts); real-weights behavior outstanding on criteria 1, 3, 4, 5. No criterion FAILED.

### Required Artifacts

| Artifact | Expected | Status | Details |
|----------|----------|--------|---------|
| `crates/paladin-llm/src/local/embedding.rs` (1901 lines) | Adapter, typed errors, platform scope, token count, runtime claim | VERIFIED | Substantive; wired through `EmbeddingPort` impl and facade re-export; no TBD/FIXME/XXX/TODO markers. |
| `crates/paladin-ports/src/output/embedding_port.rs` | `Embedding::new`, `truncated`, `non_exhaustive` | VERIFIED | Lines 347-393. |
| `tests/local_embeddings_feature_guard.rs` | Keeps feature out of default and `full` | VERIFIED (see WR-05) | 4 tests pass. |
| `crates/paladin-llm/tests/local_embedding_real.rs` | Real-weights `#[ignore]` tests | PRESENT | 6 `#[ignore]` occurrences (five tests plus a doc mention); cannot run here. |
| `68-EMBED01-EVIDENCE.md` | EMBED-01 evidence | VERIFIED | Verbatim command output, honest about GraphQL refusal. |
| `68-HUMAN-RUNBOOK.md` | EMBED-10 procedure | VERIFIED | Procedure only, claims nothing ran. |
| `68-HUMAN-EVIDENCE.md` | Recorded real-weights run | MISSING | Expected: must be created by a person (D-09). |

### Key Link Verification

| From | To | Status | Details |
|------|----|--------|---------|
| `try_new` to `check_telemetry_disabled`, `load_backend_for_host`, `claim_runtime` | Guard, platform, runtime verification, claim | WIRED | embedding.rs:666-697 and constructor docs. |
| `embed_many` to `Embedding::new().with_token_count().with_truncated()` | Port output | WIRED | embedding.rs:915-919. |
| Facade `local-embeddings` to `paladin-llm/local-embeddings` | Feature forward | WIRED | Cargo.toml:537; guard test `local_embeddings_still_forwards` passes. |
| CI `Coverage summary` to `scripts/coverage.sh` scope | Tripwire | WIRED | ci.yml:1586-1598. Not executed here (no CI). |

### Requirements Coverage

All ten IDs appear in at least one plan's frontmatter (01: EMBED-05; 02: 02, 08; 03: 09; 04: 10; 05: 05; 06: 03, 04, 06, 07; 07: 05, 02, 10; 08: 04, 07, 06; 09: 01, 10, 08, 09). No orphaned requirement.

| Requirement | Plans | Status | Evidence |
|-------------|-------|--------|----------|
| EMBED-01 | 09 | SATISFIED | `68-EMBED01-EVIDENCE.md`; REQUIREMENTS.md marked complete. |
| EMBED-02 | 02, 07 | NEEDS HUMAN | Off-by-default and not in `full` verified; the "can embed text offline" half needs real weights. REQUIREMENTS.md correctly Pending. |
| EMBED-03 | 06 | SATISFIED | Typed variants, `is_permanent`, tests. |
| EMBED-04 | 06, 08 | NEEDS HUMAN | Recipe and Linux-only statement present; Hugging Face pins unverified. REQUIREMENTS.md correctly Pending. |
| EMBED-05 | 01, 05, 07 | NEEDS HUMAN | Implemented and unit-tested on a fake backend; real tokenizer behaviour (FA-68-07-b/c) unverified. REQUIREMENTS.md correctly Pending. |
| EMBED-06 | 06, 08 | SATISFIED | Guard kept, cited. Citation not independently fetched. |
| EMBED-07 | 06, 08 | SATISFIED | No enforcement exists; docs and module doc corrected; stale claim grep empty. |
| EMBED-08 | 02, 09 | SATISFIED | `paste` row, pin comment, advisory-register check, `cargo deny` (bans/licenses/sources) re-run. Full `make security` per 68-09 only. |
| EMBED-09 | 03, 09 | SATISFIED | Clippy and `cargo doc -D warnings` re-run on the two touched crates; docs list the feature. Workspace-wide run is 68-09's. |
| EMBED-10 | 04, 07, 09 | NOT YET (human_needed) | Coverage treatment is stated and enforced by tripwire; the human-run evidence file is absent. |

### Review warnings against must-haves (68-REVIEW.md, advisory)

| ID | Contradicts a must-have? | Assessment |
|----|--------------------------|------------|
| WR-01 | Contradicts the module-doc claim (embedding.rs:10-15, "loaded with `ort::init_from(<verified path>)`; the loader-path variable is never consulted"), not a ROADMAP criterion or a plan truth. `ort` rc.13 `load_dynamic` keeps the first library loaded (`G_ORT_LIB.get_or_try_init`, lib.rs:169); the adapter discards `commit()`'s result (`_first_commit`, embedding.rs:690). If other code initialised `ort` first, the verified path is recorded but not the one in use. | WARNING. Integrity guarantee holds only when this adapter is the first `ort` user in the process. Recommend a follow-up fix (refuse when `commit()` is false and no path was recorded). Not a phase-goal failure. |
| WR-02 | Module doc overstates ("the very bytes ... handed"), though the user guide documents the hash-then-`dlopen` gap and tells operators to lock down `DIR`. | WARNING. Doc-only fix or `/proc/self/fd` load. |
| WR-03 | `try_new_with_env` is public and lets a caller bypass the guard or spec pins. Does not contradict a roadmap criterion; it weakens the guard's strength against a malicious or careless caller. | WARNING. Make `pub(crate)` or hidden. |
| WR-04 | `Worker` (also returned for a poisoned lock) is classed non-permanent, which can loop retries forever on a poisoned lock. Touches EMBED-03 only at the edge: all the named setup failures are permanent. | WARNING. |
| WR-05 | Feature guard does not follow `?/` weak features or another crate's aggregate feature. The truth "`full` does not enable `local-embeddings`" holds today (confirmed by test and manifest read); the guard is weaker at catching future regressions than its doc says. | WARNING. Current truth unaffected. |

IN-02 (stale "three real-weights tests" in testing-guide.md:560; there are five) is a doc inaccuracy in a coverage-treatment sentence; fix with the review follow-ups.

### Anti-Patterns Found

None blocking. No TBD, FIXME, XXX or TODO markers in the touched Rust files. No stubs: the adapter and tests are substantive.

### Behavioral Spot-Checks

| Behavior | Command | Result | Status |
|----------|---------|--------|--------|
| Feature not in default or `full` | `cargo test --test local_embeddings_feature_guard --locked --offline` | 4 passed | PASS |
| Adapter unit tests | `cargo test -p paladin-llm --features local-embeddings --lib local::embedding` | 30 passed | PASS |
| No hub or HTTP client in tree | `cargo test -p paladin-llm --features local-embeddings --test local_embedding_deps` | 1 passed | PASS |
| Clippy bar | `cargo clippy -p paladin-llm -p paladin-ports --all-targets --all-features --locked --offline -- -D warnings` | clean | PASS |
| Doc bar | `RUSTDOCFLAGS="-D warnings" cargo doc -p paladin-llm -p paladin-ports --all-features --no-deps` | clean | PASS |
| Advisory register | `./scripts/check-advisory-register.sh` | 13 rows ok | PASS |
| cargo-deny (offline subset) | `cargo deny --offline check bans licenses sources` | ok | PASS |
| Real-weights tests | `--ignored` | not runnable (no weights, huggingface.co blocked) | SKIP, human |

### Probe Execution

Step 7c: no probe scripts declared by the phase plans; none run.

### Human Verification Required

#### 1. EMBED-10 real-weights run (blocks marking EMBED-02, 04, 05 and 10 complete)

**Test:** Follow `68-HUMAN-RUNBOOK.md` on a networked Linux x86_64 host and write `68-HUMAN-EVIDENCE.md` with verbatim output.
**Expected:** Five ignored tests pass with `ORT_DISABLE_TELEMETRY=1`; the Hugging Face pins and URL match; token counts match the reference tokenizer; 512 not truncated and 513 truncated; vectors agree with `sentence-transformers`; no outbound connection over the 150-second hold; telemetry strings noted.
**Why human:** huggingface.co is blocked here and CI holds neither weights nor the library.

#### 2. Coverage figure

**Test:** Read the `Lines:` figure from the phase PR's `Coverage` job.
**Expected:** At or above 82 %; the tripwire step passes.
**Why human:** cargo-llvm-cov, Redis and RustFS are not available here.

### Gaps Summary

No gaps. Every automatable must-have verified, and I found no contradiction between SUMMARY claims and the code on what I checked. I did not re-run the workspace-wide gate (`cargo test --workspace`, `make api-surface`, `make check-gates`, `check-semver.sh`); those rest on 68-09-SUMMARY.md. The phase is `human_needed` because EMBED-10 needs `68-HUMAN-EVIDENCE.md`, and EMBED-02, 04 and 05 are only fully proven on real weights. The five review warnings are real but non-blocking; WR-01 is the most material (a verified-library integrity claim that holds only when no other code initialised `ort` first) and is worth a follow-up fix before the feature is called production-grade.

---

_Verified: 2026-12-15_
_Verifier: Claude (gsd-verifier)_

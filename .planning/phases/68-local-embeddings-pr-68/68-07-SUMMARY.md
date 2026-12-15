---
phase: 68-local-embeddings-pr-68
plan: 07
subsystem: llm
tags: [embedding, local-embeddings, token-count, truncation, tokenizer, real-weights-tests]
status: complete

requires:
  - phase: 68-local-embeddings-pr-68
    provides: "68-05 Embedding.truncated / with_truncated; 68-06 typed local embedder in embedding.rs"
provides:
  - "Every local Embedding carries token_count = Some(n) (real, uncapped, special tokens included) and truncated == (n > max_length)"
  - "EmbedBackend seam returning (vector, uncapped count) per text; count-only second tokenization in FastembedBackend"
  - "Ignored real-weights tests asserting counts 511/512/513/2002, truncation flags and the 512 effective window, plus a JSON vector dump for the EMBED-10 reference comparison"
affects: [68-08, 68-09]

tech-stack:
  added: []
  patterns:
    - "Count seam: backend returns one raw vector and one uncapped count per text; arithmetic (u32 conversion, truncated comparison, caller-order restore) lives outside the backend and is tested with the fake"
    - "Tokenizer reached through a boxed closure over a clone of the public fastembed field, so no tokenizers type is named and no dependency is added"

key-files:
  created: []
  modified:
    - crates/paladin-llm/src/local/embedding.rs
    - crates/paladin-llm/tests/local_embedding_real.rs

key-decisions:
  - "Count comes from a second, count-only tokenization (clone of TextEmbedding::tokenizer, truncation and padding off, encode(text, true)), because fastembed 7.1.0 truncates inside its tokenizer and discards the encoding (D-06 amended); documented in the module doc, on FastembedBackend and on embed_many"
  - "A count that does not fit u32 is LocalEmbeddingError::Inference, never saturated or capped"
  - "The backend itself rejects a vector-count mismatch with the text count, in addition to run_sorted's own length check"

patterns-established:
  - "Behaviour that cannot run without weights (the real tokenizer count) is covered by ignored tests that compile in CI and a human runbook; the arithmetic around it is covered by fake-backend unit tests"

requirements-completed: []
requirements-advanced: [EMBED-05, EMBED-02, EMBED-10]

duration: n/a
completed: 2026-12-15
---

# Phase 68 Plan 07: Real token count and truncation flag on every local embedding Summary

Every embedding the local adapter returns now carries its real, uncapped pre-truncation token count (special tokens included) and a `truncated` flag that is true exactly when that count exceeds the 512-token window, taken from a count-only second tokenization through fastembed's public tokenizer with no new dependency.

Tracer gate pre-approved by user (Task 1 is the tracer; execution continued straight into Task 2 without a checkpoint).

## Tasks and commits

| Task | Name | Commit |
|------|------|--------|
| 1 (tracer) | Every local embedding reports its real token count and whether it was cut | bd7740a |
| 2 | Real-weights tests assert counts, the 512 window and truncation, and dump reference vectors | 02f6e77 |

TDD for Task 1: RED was the updated fake backend and new tests failing to compile against the old `Vec<Vec<f32>>` seam; GREEN was the seam change plus the count path.

## What changed

- `EmbedBackend::embed` now returns `Result<Vec<(Vec<f32>, usize)>, String>`: one raw vector and one uncapped count per text, in input order.
- `FastembedBackend` gained `count: TokenCounter` (`Box<dyn Fn(&str) -> Result<usize, String> + Send>`). `load_backend_for_host` clones `text_model.tokenizer` once after `try_new_from_user_defined`, calls `with_truncation(None)` (error becomes `ModelLoad`) and `with_padding(None)`, and moves the clone into the closure, which returns `encode(text, true)`'s length.
- `run_sorted` returns `(vector, count)` pairs in caller order; its existing length check covers the pairs.
- `embed_many` converts each count with `u32::try_from` (failure is `Inference("token count N does not fit u32")`) and builds `Embedding::new(..).with_token_count(count).with_truncated(raw_count > spec.max_length)`.
- Docs: module-doc bullet "Reports the real token count and whether the text was cut", the doc on `FastembedBackend` (the second-pass rationale, special tokens included) and on `embed_many`.
- `Cargo.lock` and `crates/paladin-llm/Cargo.toml` are unchanged; no `tokenizers` dependency, no feature; `local_embedding_deps` passes.

## Tests added

Unit (fake backend, byte length as the count): `token_count_is_reported_for_every_text`, `truncated_flips_above_the_window` (512 false, 513 true, 600 true), `counts_follow_caller_order` (20 mixed lengths), `short_count_list_is_an_inference_error` (surfaces as `ProviderError`), `a_count_that_does_not_fit_u32_is_an_inference_error` (64-bit targets), `empty_text_is_invalid_input` extended with the one-text batch, `vectors_are_unit_norm_and_sized` now expects `Some(5)` and `truncated == false`.

Ignored real-weights (compiled, not run here): `token_count_and_truncation_on_real_weights` (509/510/511/2000 `a` words give 511/512/513/2002, truncated false/false/true/true, the 510/511/2000 vectors equal within 1e-6, the 509 vector different) and `dump_vectors_for_reference_comparison` (three fixed texts as JSON lines: text, model, token_count, truncated, vector). The file now has five `#[ignore]`d tests and five `#[tokio::test]` attributes.

## Verification

- `cargo test -p paladin-llm --features local-embeddings --lib local::embedding --locked`: 30 passed.
- `cargo test -p paladin-llm --features local-embeddings --test local_embedding_deps --locked`: pass (no `hf-hub`, `ureq`, `reqwest`).
- `cargo fmt --all --check`, `cargo clippy -p paladin-llm --all-targets --all-features --locked -- -D warnings`, `RUSTDOCFLAGS="-D warnings" cargo doc -p paladin-llm --all-features --no-deps --locked`, `cargo metadata --locked --offline --all-features`: clean.
- `cargo test -p paladin-llm --features local-embeddings --test local_embedding_real --no-run --locked`: builds. `make api-surface`: unchanged (4346 items).
- Acceptance greps: `Result<Vec<(Vec<f32>, usize)>, String>` 4 matches, `token_count.is_none()` 0, `special tokens` 4, `second` 5, `Some(2002)` 1, `68-HUMAN-EVIDENCE.md` 1, ignore and tokio::test counts 5 and 5.
- Not run: the `#[ignore]`d real-weights tests (huggingface.co is blocked, weights not on disk). `make security` not run (no dependency change).

## Deviations from Plan

None - plan executed as written. One small addition inside the task's scope: `FastembedBackend::embed` also rejects a model that returns a different number of vectors than texts before zipping with the counts, so a short result cannot silently drop a count.

## Requirements

- **EMBED-05 left Pending.** The `truncated` carrier (68-05) and the full count/flag arithmetic (this plan) are proven by fake-backend unit tests, but the real tokenizer count (511/512/513/2002 on real weights, and the reference tokenizer comparison) can only be run in the human real-weights run, so the "token count" half is not proven by a test executed here. The phase verifier settles it once 68-HUMAN-EVIDENCE.md is filled.
- **EMBED-02 and EMBED-10 left Pending** per instruction; this plan supplies the ignored assertions and the vector dump EMBED-10 needs.

## Known Stubs

None.

## Threat Flags

None beyond the plan's register. Mitigations applied: T-68-13 (count from the real tokenizer, never capped, `u32` overflow is an error, 512/513 boundary tests), T-68-14 (closure over the public `tokenizer` field, manifests and lockfile unchanged, `local_embedding_deps` green). T-68-15 accepted (the second pass doubles an already-linear cost).

## Flagged assumptions carried forward

- FA-68-07-b/c: that the effective window is 512 and that `a` is one bge-small token are confirmed only by the ignored real-weights run; if the run shows otherwise, correct the expected counts from the reference tokenizer and record that in 68-HUMAN-EVIDENCE.md.

## Self-Check: PASSED

Commits bd7740a and 02f6e77 present on HEAD; both `files_modified` files changed; `Cargo.lock` and `crates/paladin-llm/Cargo.toml` untouched.

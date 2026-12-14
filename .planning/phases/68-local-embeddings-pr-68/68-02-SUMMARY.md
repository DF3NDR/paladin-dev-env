---
phase: 68-local-embeddings-pr-68
plan: 02
subsystem: build-features
tags: [features, local-embeddings, fastembed, ort, supply-chain, advisory-register]
status: complete

requires: []
provides:
  - "`full` no longer enables `local-embeddings`; the offline embedder is reached only by naming the feature"
  - "tests/local_embeddings_feature_guard.rs: transitive-closure guard over facade and paladin-llm feature tables, with a positive control"
  - "fastembed / ort pin comment stating the verified reasons"
  - "RUSTSEC-2024-0436 (paste) row re-measured on 2026-12-14"
affects: [68-03, 68-04, 68-05, 68-07]

tech-stack:
  added: []
  patterns:
    - "Feature-reachability guard: shell out to `cargo metadata --no-deps` and walk the feature table transitively, so an indirect re-introduction is caught, not only a literal entry"

key-files:
  created:
    - tests/local_embeddings_feature_guard.rs
  modified:
    - Cargo.toml
    - crates/paladin-llm/Cargo.toml
    - SECURITY-EXCEPTIONS.md

key-decisions:
  - "The pin comment states the verifiable form of the owner's wording: `ort` 2.0 has only release candidates, so there is no stable 2.x line that receives fixes. The claim of no security-patch commitment is unverifiable from source (RESEARCH A6) and is not asserted."
  - "deny.toml left unchanged: its ignore comment already carries the tokenizers provenance, and `all-features = true` still compiles the paste path."

requirements-completed: []

duration: n/a
completed: 2026-12-14
---

# Phase 68 Plan 02: Keep local-embeddings opt-in and make the registers true Summary

`local-embeddings` is out of the facade's `full` feature, a closure-walking guard test keeps it out, the `fastembed` / `ort` pin comment now states the real reasons, and the `paste` register row records the Phase 68 re-measurement with `make security` green.

Tracer gate pre-approved by user (Task 1 is the tracer; execution continued straight into Task 2).

## Tasks

| Task | Name | Commit | Files |
|------|------|--------|-------|
| 1 (tracer, tdd) | local-embeddings out of `full`, guarded | 33b8287 | Cargo.toml, tests/local_embeddings_feature_guard.rs |
| 2 | Pin comment and `paste` row | b9e6cfc | crates/paladin-llm/Cargo.toml, SECURITY-EXCEPTIONS.md |

There is no separate RED commit: the guard test and the manifest fix are one commit by plan design, and the RED run was made on the unmodified manifest (parent commit 175f61d) before the edit.

## RED evidence (Task 1)

`cargo test --test local_embeddings_feature_guard --locked` on the pre-edit manifest (3 passed, 1 failed):

```
test full_does_not_enable_local_embeddings ... FAILED
thread 'full_does_not_enable_local_embeddings' panicked at tests/local_embeddings_feature_guard.rs:89:5:
`paladin-ai full` must not enable local-embeddings (transitive closure: {"cli", ..., "local-embeddings", ..., "paladin-llm/local-embeddings", ...})
```

After the edit all four tests pass (`full_does_not_enable_local_embeddings`, `default_does_not_enable_local_embeddings`, `local_embeddings_still_forwards`, `closure_walk_is_not_vacuous`).

## Measurements (2026-12-14)

(a) `cargo tree --locked --offline --workspace --all-features -e normal,build,dev -i paste`: one path only.

```
paste v1.0.15 (proc-macro)
└── tokenizers v0.23.2
    └── fastembed v7.1.0
        └── paladin-llm v0.11.1 (crates/paladin-llm)
            └── (workspace parents: paladin-ai, paladin-content, paladin-eval, paladin-memory, paladin-battalion [dev], paladin-doc-examples)
```

(b) `cargo tree --locked --offline --workspace --all-features -i ort-sys` succeeded with a single version:

```
ort-sys v2.0.0-rc.13
└── ort v2.0.0-rc.13
    ├── fastembed v7.1.0
    │   └── paladin-llm v0.11.1
    └── paladin-llm v0.11.1
```

(c) `cargo tree -p paladin-ai -e normal,build --prefix none --locked --offline` filtered for `fastembed`, `ort`, `tokenizers`, `paste`: 0 lines.

Also: `cargo tree -p paladin-ai --features full -e normal,build` shows 0 `fastembed` lines; `--features local-embeddings -e normal` shows `fastembed v7.1.0`.

(d) `[[exception]]` rows in SECURITY-EXCEPTIONS.md: 13 before, 13 after. One `RUSTSEC-2024-0436` row and one `deny.toml` entry. `review_date = "2027-03-01"` retained.

## Verification

- `cargo fmt --all --check` clean; `cargo metadata --locked --offline --all-features` succeeds; `Cargo.lock` untouched.
- `./scripts/check-advisory-register.sh`: 13 register rows checked against 13 `deny.toml` and 4 `.cargo/audit.toml` ignore entries, all clauses satisfied.
- `make security` exit 0 (cargo-audit and cargo-deny; "advisories ok, bans ok, licenses ok, sources ok"). The advisory database fetch worked, so the offline fallback of step 4 was not needed.
- `git diff HEAD~1 -- crates/paladin-llm/Cargo.toml` changes comment lines only; the `fastembed`, `ort` and `sha2` lines are byte-identical.
- `grep -c 'MSRV 1.88'` in paladin-llm/Cargo.toml: 0; `release candidate`, `ADR-0064` and `links = "onnxruntime"` each present; `Phase 68 re-examines` gone from the register.
- `grep -c passthrough Cargo.toml`: 2 before, 1 after.

## Deviations from Plan

None. The plan executed as written.

## Notes for the verifier

- `make deny` prints six `advisory-not-detected` warnings (RUSTSEC-2024-0436, -0449, 2025-0057, -0119, -0134, 2026-0249), every one of them an unmaintained-class advisory on a transitive crate. They are warnings, not failures, and apply to all unmaintained-class ignores alike (cargo-deny 0.22.3 scopes unmaintained advisories to workspace crates by default), so they are independent of this plan's change; I did not reproduce them on the parent commit. Out of scope here.
- `cargo doc -D warnings` defect in paladin-llm `sampling.rs` is pre-existing and owned by 68-03; not touched.

## Requirements

EMBED-02 and EMBED-08 are left Pending in REQUIREMENTS.md. This plan delivers the "not part of `full`" half of EMBED-02 and the pin comment, `paste` row and `make security` parts of EMBED-08, but both are worded in terms of the whole feature and the whole new dependency set, which later plans in the phase also touch; the phase verifier settles them.

## Known Stubs

None.

## Threat Flags

None. No network surface, auth path or schema change was added. T-68-02 (supply chain via `full`) is mitigated by the removal plus the guard; T-68-03 (register repudiation) by the dated re-measurement and the green gates.

## Self-Check: PASSED

- tests/local_embeddings_feature_guard.rs: FOUND
- Commits 33b8287 and b9e6cfc: FOUND

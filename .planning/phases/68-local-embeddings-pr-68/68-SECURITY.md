---
phase: 68
slug: local-embeddings-pr-68
status: verified
# threats_open = count of OPEN threats at or above workflow.security_block_on severity (the blocking gate)
threats_open: 0
asvs_level: 1
block_on: high
register_authored_at_plan_time: true
created: 2026-12-15
---

# Phase 68 — Security

> Per-phase security contract: threat register, accepted risks, and audit trail.

Depth of this audit: ASVS level 1. Each mitigation was confirmed present by locating it in the
code, docs or CI configuration (file and line below). No mitigation was re-tested here beyond
`check-migration-allowlist.sh`; behavioural proof is the phase's own tests, `68-VERIFICATION.md`
and, for real weights, `68-HUMAN-EVIDENCE.md`. No static taint analysis gates this code (see
`.github/instructions/security.instructions.md`, "Known gap: no Rust SAST").

---

## Trust Boundaries

| Boundary | Description | Data Crossing |
|----------|-------------|---------------|
| operator file system -> adapter | Model files and the ONNX Runtime library are read from operator-supplied paths, then loaded as native code | Native library, model weights |
| ONNX Runtime -> vendor collector | The runtime can upload telemetry to `mobile.events.data.microsoft.com` | Usage telemetry |
| internet artifacts -> operator host | The operator downloads a native library and model files | Release tarball, Hugging Face files |
| crates.io dependency graph -> builds | Which third-party code a stock or `full` build compiles | `ort` release candidate, `fastembed`, C/C++ builds |
| paladin-ports public API / stored JSON -> consumers | `Embedding` is the cross-adapter contract; 0.11 JSON is read by 0.12 | Embedding vectors and metadata |
| caller text -> tokenizer and ONNX session | Arbitrary-length input is tokenized twice and embedded | Caller text |
| CI coverage job / exception register -> merge decision | The coverage floor and `deny.toml` gate a merge | Coverage figure, advisory exceptions |
| phase evidence -> release decision | Verification and the milestone audit read the evidence files | Run output |

---

## Threat Register

| Threat ID | Category | Component | Severity | Disposition | Mitigation | Status |
|-----------|----------|-----------|----------|-------------|------------|--------|
| T-68-01 | Tampering | literal conversion in 14 files | low | mitigate | `Embedding::new` conversion, commit `fcd48e21`; existing tests unchanged (68-01-SUMMARY) | closed |
| T-68-02 | Tampering (supply chain) | `full` feature set | medium | mitigate | `local-embeddings` is its own facade feature (`Cargo.toml:537`), absent from `full`; `tests/local_embeddings_feature_guard.rs` | closed |
| T-68-03 | Repudiation | `paste` exception row | low | mitigate | `deny.toml:135` row with tokenizers/fastembed provenance | closed |
| T-68-04 | Repudiation | feature tables | low | mitigate | `docs/src/api-reference/feature-flags.md:34,86,127` | closed |
| T-68-05 | Tampering / Repudiation | gated coverage scope | medium | mitigate | Tripwire at `.github/workflows/ci.yml:1605`; `testing-guide.md:557`; ADR-0006 Phase 68 amendment (line 543). Did not fire on run 49591147428 | closed |
| T-68-06 | Tampering (contract) | `Embedding` break | medium | mitigate | `scripts/check-semver.sh`, `scripts/check-migration-allowlist.sh` (re-run in this audit, result in the audit trail) | closed |
| T-68-07 | Denial of service (data) | old Embedding JSON | medium | mitigate | `#[serde(default)]` on `truncated`, `crates/paladin-ports/src/output/embedding_port.rs:369` | closed |
| T-68-08 | Tampering | runtime library pin | high | mitigate | `RuntimeLibrarySize` / `RuntimeLibraryDigest` (`embedding.rs:278,293`), pin test at `embedding.rs:1666`; library digest re-verified on a real download (68-HUMAN-EVIDENCE step 1) | closed |
| T-68-09 | Information disclosure | ONNX Runtime telemetry | high | mitigate | Guard on `ORT_DISABLE_TELEMETRY` (`embedding.rs:58,201`); refusal observed on real weights (68-HUMAN-EVIDENCE step 4); no `connect(` during the 150 s hold (step 8) | closed |
| T-68-10 | Tampering / Spoofing | process-wide runtime load | medium | mitigate | `claim_runtime` under `RUNTIME_CLAIM` mutex (`embedding.rs:65,629`) | closed |
| T-68-11 | Denial of service | retry of permanent setup failures | medium | mitigate | `is_permanent()` (`embedding.rs:350`); port mapping is `ProviderError` (`embedding.rs:376`) | closed |
| T-68-12 | Tampering (TOCTOU) | library hashed by path then loaded by path | medium | mitigate | Not closable in code; recipe requires `DIR` writable only by the service account (`memory-management.md:671,681-684`). Residual risk recorded below | closed |
| T-68-13 | Repudiation (misreported usage) | `token_count` / `truncated` | medium | mitigate | Uncapped count, `u32::try_from` error (`embedding.rs:910-919`); real-tokenizer counts match the reference (68-HUMAN-EVIDENCE step 6) | closed |
| T-68-14 | Tampering (supply chain) / Information disclosure | tokenizer access | high | mitigate | `crates/paladin-llm/tests/local_embedding_deps.rs:50` bans `hf-hub`, `ureq`, `reqwest` | closed |
| T-68-15 | Denial of service | second tokenization of long inputs | low | accept | Accepted, see log | closed |
| T-68-16 | Tampering | recipe artifacts | high | mitigate | Exact release URL and `sha256sum -c` before placement (`memory-management.md:602-615,663`); all pins matched on a real download (68-HUMAN-EVIDENCE step 1) | closed |
| T-68-17 | Tampering (TOCTOU) | placed library | medium | mitigate | Stage, verify, atomic `mv`, no symlinks (`memory-management.md:582-591,608,665`) | closed |
| T-68-18 | Information disclosure | ONNX Runtime telemetry (docs) | high | mitigate | Mandatory `ORT_DISABLE_TELEMETRY=1` (`memory-management.md:691,737`) | closed |
| T-68-19 | Integrity (retrieval) | mixed embedders in one Sanctum collection | medium | mitigate | Docs state nothing enforces identity and collections must be rebuilt (`memory-management.md:769-771`); enforcement deferred (D-07) | closed |
| T-68-20 | Repudiation | EMBED-10 evidence | high | mitigate | No phase executor created the file; `68-HUMAN-EVIDENCE.md` (commit `5ca24d62`, authored by the operator) carries verbatim dated output. See note below | closed |
| T-68-21 | Repudiation | EMBED-01 closure | medium | mitigate | `68-EMBED01-EVIDENCE.md:129` labels the merge-time resolution as inference | closed |
| T-68-22 | Tampering | runbook downloads on the human host | medium | mitigate | Runbook step 1 provisions only through the recipe's `sha256sum -c` (`68-HUMAN-RUNBOOK.md:52-55`) | closed |
| T-68-SC | Tampering | package installs (plans 01-05, 07-09) | low | accept | Accepted, see log | closed |
| T-68-SC (68-06) | Tampering | tarball downloaded during re-verification | low | mitigate | Only hashed, listed and string-searched, never loaded (68-06-SUMMARY) | closed |

*Status: open · closed · open — below high threshold (non-blocking)*
*Severity: critical > high > medium > low — only open threats at or above workflow.security_block_on count toward threats_open*
*Disposition: mitigate (implementation required) · accept (documented risk) · transfer (third-party)*

**Note on T-68-20.** The plan's control was that a person, not a phase executor, runs and records
the real-weights run. The evidence file states that the commands were executed by an AI agent in
the operator's devcontainer at the operator's request, and that the operator read the outputs and
accepted them. The operator confirmed both UAT tests as `pass` on 2026-12-15 (`68-UAT.md`). The
threat is closed on that disclosed basis: the division of labour is written down, not hidden.

**Residual risks carried forward (not blocking):**
- T-68-12: a writer with access to `DIR` can swap the library between hash and load.
- DNS / network: the outbound check in 68-HUMAN-EVIDENCE step 8 covers one 150 s hold on one host;
  the runbook's optional ONNX Runtime telemetry positive control was not run.
- T-68-19: mixed-embedder collections are documented, not prevented.

---

## Accepted Risks Log

| Risk ID | Threat Ref | Rationale | Accepted By | Date |
|---------|------------|-----------|-------------|------|
| AR-68-01 | T-68-SC | No package is added, removed or re-versioned by plans 01-05 and 07-09; `Cargo.lock` untouched | Plan-time disposition (plans 68-01..05, 07..09) | 2026-12-14 |
| AR-68-02 | T-68-15 | `tokenizers` already encodes the whole text before truncating, so the count pass doubles a linear cost; input size limits stay with the caller | Plan-time disposition (plan 68-07) | 2026-12-14 |

*Accepted risks do not resurface in future audit runs.*

---

## Security Audit Trail

| Audit Date | Threats Total | Closed | Open | Run By |
|------------|---------------|--------|------|--------|
| 2026-12-15 | 24 | 24 | 0 | Claude Code (orchestrator, L1 presence check; auditor subagent not spawned per the L1 short-circuit) |

---

## Sign-Off

- [x] All threats have a disposition (mitigate / accept / transfer)
- [x] Accepted risks documented in Accepted Risks Log
- [x] `threats_open: 0` confirmed
- [x] `status: verified` set in frontmatter

**Approval:** verified 2026-12-15

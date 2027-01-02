# Roadmap: Paladin

## Overview

**Paladin already works.** It ships at v0.7.0 with a Cargo workspace of ten library crates plus a
`doc-examples` crate and the root `paladin-ai` facade, 22 runnable examples, an HTTP API with
OpenAPI and SSE streaming, a `paladin-server` binary, a 112 MB multi-arch Docker image and
reference Kubernetes manifests. (**Amended by Phase 4, dated 2026-08-03, citing
`04-release-measurement.md`**: the "22 runnable examples" figure traces to a Milestone 1 Epic 10
validation report ("22/22 examples compiling") and has since gone stale — the shipped tree carries
**47** `.rs` files under `examples/`, of which four are declared `[[example]]` targets gating on
non-default features (`vision`, `content-processing`, `web-server`); no crate under `crates/` ships
its own `examples/` directory. The shipped tree outranks an ingested count under this project's
precedence order. Going forward the gate REL-05 and ROADMAP criterion 5 express is "every example
target builds", not a count, so this figure cannot go stale the same way again.)

**This planning corpus is a historical record of twelve shipped milestones plus a verified-defect
and deferred-work forward scope. It is not a greenfield plan.** Across the 263 documents in
`.project/`, 7,511 of 8,053 task items are checked (93%) — and five runs of direct code
verification found the shipped tree *ahead of* even that figure in most places. **This roadmap does
not build the framework. It closes out milestones that already shipped, fixes what verification
proved broken, and builds the one epic-set nobody ever started.**

The sixteen phases fall into four kinds of work, and it is worth naming them before the detail:

| Kind | Phases | What it is |
|---|---|---|
| **Record** | 1, 5, 7, 10, 13 | Make `.planning/` describe the code as it actually is, so nobody re-plans shipped work or applies a superseded PRD literally |
| **Verified defect** | 8, 12 | Fix the things direct verification proved broken — a permanently red CI job, missing annotations, disabled doctests, leaked dependencies, a duplicated audit job |
| **Decision** | 9, 11, 14 | Answer the questions the corpus left open, including the ones with a correctness or security consequence attached |
| **Genuinely unbuilt** | 2, 3, 4, 6, 15, 16 | The residual functional gaps, the quality gates, and the two deferred registers whose work was never started |

### The milestone arc this roadmap closes out

**M1-M3 built capability.** Paladin, Garrison, Arsenal, the four base Battalion patterns, Herald,
Citadel, Commander and the Armory CLI (M1); then Sanctum vector memory and RAG, Sentinel vision,
autonomous agents, Conclave, Council, Grove and the Maneuver Flow DSL (M2); then the completion
pass over all of it (M3).

**M4-M8 dismantled and rebuilt the structure that capability lived in**, at considerable cost and
with almost no feature work: feature-flag expansion and port hardening (M4), the monolith becoming
a Cargo workspace (M5), four layer relocations (M6), four more crate extractions and the first
crates.io publish (M7), and a facade cleanup that a dated reconciliation then audited against the
tree and took further than its own plan allowed (M8).

**M9-M12 finished, hardened, documented and exposed it.** M9 completed the half of the platform
M4-M8 had left alone — a real `execute_workflow()`, a workflow repository with crash recovery,
scheduler/queue/event validation, the bidirectional content-agent bridge and user/admin RBAC. M10
made it releasable: pre-commit, cargo-audit + cargo-deny + OSV-Scanner, a CycloneDX SBOM,
cargo-release with dependency-ordered publishing, and — after an incident — main-only tag
enforcement. M11 documented it into an mdbook with 227 broken links repaired and linkcheck as an
error. M12 exposed it over HTTP, **and it exists because M11's documentation epic wrote down a
capability gap instead of papering over it.**

### What the phases do, in order

**Milestone 1 close-out (Phases 1-4)** is short and specific. Make the planning record match the
shipped code and give each of the six contested type/gate definitions one recorded answer
(Phase 1). Close the residual functional gaps verification exposes and apply those definitions in
code (Phase 2). Make the quality numbers real rather than aspirational (Phase 3). Make the release
coherent — one version, one edition, a defensible advisory posture, reviewed docs, the whole gate
suite green (Phase 4).

**Milestone 2-3 close-out (Phases 5-6)** is shorter still, and that is the finding rather than an
omission. Sanctum, RAG, Sentinel vision, autonomous planning and handoffs, Conclave, Council,
Grove, the Maneuver Flow DSL, the enhanced CLI, Herald consolidation, the Paladin registry and the
scheduler port **all ship in the v0.7.0 tree.** What is missing is the record (Phase 5). Exactly one
defect in run-2 scope is verified open, and it closes alongside whatever Phase 5 exposes (Phase 6).

**Milestone 4-6 close-out (Phases 7-8)** covers the three milestones that restructured what M1-M3
built. All of it shipped, and unusually for this corpus it was verified directly against
`Cargo.toml` contents and type definitions rather than inferred. Phase 7 records what shipped and
answers the variant pairs; **Phase 8 is the first phase whose scope is entirely verified defects.**

**Milestone 7-8 close-out (Phases 9-11)** is the first block where the *record* is in better shape
than the gates. The 2026-06-04 reconciliation is the most reliable document in the corpus — every
verifiable claim in it matches the tree, including a `println!` residue count exact to the
occurrence. So Phase 9 fixes the gates rather than the record and **carries the only dated item in
the corpus, a RustSec acceptance expiring 2026-09-30**. Phase 10 writes down what M7-M8 delivered.
Phase 11 disposes of the deferred registers.

**Milestone 9-12 + Deferred-QA close-out (Phases 12-16)** is where the last of the forward work
lives, and it splits cleanly. Phase 12 deletes eighteen lines of CI that falsify a completed
milestone's own success metric, and gives thirteen advisory suppressions an owner and a date.
Phase 13 records what four milestones delivered and answers two seams M12 left as defaults.
Phase 14 closes the gap between what the project's interfaces *advertise* and what they *do* — an
API documented as JWT and implemented as opaque tokens, a Kubernetes Deployment against an
in-process token store, and an LLM capability flag that over-reports. Phase 15 builds the quality
gates Deferred-QA Epic 25 specified and nobody started, then closes the coverage register those
gates measure. Phase 16 finishes Milestone 11's documentation currency — **the only open checkbox
count in all 542 that survives verification** — and decides the fate of an architecture document
frozen at 311 lines that two milestones made invisible.

## Milestones

| Milestone | Phases | Status | Source |
|---|---|---|---|
| **Milestone 1 close-out** | 1-4 | ✅ **Shipped v0.7.1 (2026-08-04)** — [archive](milestones/v0.7.1-ROADMAP.md) | Ingest run 1 — `.project/Milestone_1-MVP` (36 docs) |
| **Milestone 2-3 close-out** | 5-6 | ✅ **Shipped v0.8.0 (2026-08-24)** — [archive](milestones/v0.8.0-ROADMAP.md) | Ingest run 2 — `.project/Milestone_2-Missing_features` + `.project/Milestone_3-Completion` (45 docs) |
| **Milestone 4-6 close-out** | 7-8 | ✅ **Shipped v0.8.0 (2026-08-24)** — [archive](milestones/v0.8.0-ROADMAP.md) | Ingest run 3 — `.project/Milestone_4-Refactor-Crates-Features` + `.project/Milestone_5-Workspace-Decomposition` + `.project/Milestone_6-Architectural-Refinements` (32 docs) |
| **Milestone 7-8 close-out** | 9-11 | ✅ **Shipped v0.8.0 (2026-08-24)** — [archive](milestones/v0.8.0-ROADMAP.md) | Ingest run 4 — `.project/Milestone_7-Production-Hardening` + `.project/Milestone_8-Facade-Cleanup-Shim-Resolution` (40 docs) |
| **Milestone 9-12 + Deferred-QA close-out** | 12-16 | ✅ **Shipped v0.8.0 (2026-08-24)** — [archive](milestones/v0.8.0-ROADMAP.md) | Ingest run 5 (FINAL) — `.project/Milestone_9-Classic-Orchestrator-Completion` + `.project/Milestone_10-CI-Hardening-Release-Automation` + `.project/Milestone_11-Documentation-Overhaul-Publish` + `.project/Milestone_12-Web-API` + `.project/Deferred-QA-CICD-Completion` + `.project/project-management` (46 docs) |
| **Provider Expansion** | 17 | ✅ **Shipped v0.8.0 (2026-08-24)** — [archive](milestones/v0.8.0-ROADMAP.md) | Forward work — not ingest-derived. Added 2026-08-15 per *Roadmap Extension Protocol* item 1. |
| **Security Tooling** | 18-21 | ✅ **Shipped v0.9.0 (2026-09-01)** — [archive](milestones/v0.9.0-ROADMAP.md) | Forward work — not ingest-derived. Added 2026-08-24 per *Roadmap Extension Protocol* item 1, closing the Rust-SAST gap the v0.8.0 milestone audit left as its one genuinely open item; extended 2026-08-25 with Phases 19-21 (publish credential, publish operations, release artifacts). |
| **Durable Agent Execution Runtime** | 22-37.1 | ✅ **Shipped v0.10.0 (2026-09-23)** — [archive](milestones/v0.10.0-ROADMAP.md). Released to crates.io as `0.10.1` (tag `v0.10.1` on merge commit `f7dae267`, 2026-09-21) after the `v0.10.0` tag published 3 of 12 crates — see MILESTONES.md. Phases 22-29 complete 2026-09-10; Phases 30-33 added 2026-09-14, complete 2026-09-16; Phases 34-37 added 2026-09-17, Phase 36.1 and 37.1 inserted; all 19 phases complete 2026-09-23 | Forward work — not ingest-derived. Added 2026-09-01, sourced from the user-authored design corpus in `.project/v0.10.0/` (program overview `00`, epic PRDs `01`-`07`, traceability matrix `08`) rather than the historical `.project/Milestone_*` ingest. **Extended 2026-09-14** with Phases 30-33 (Token Economy — Commissary anchoring, lossless accounting, primitive unification, Commissary adoption), sourced from `.project/Milestone_13-Token-Economy/` (overview + Epics 1-4). Milestone 14 (Treasurer, `.project/Milestone_14-Treasurer/`) is reserved, not roadmapped. **Extended 2026-09-17** with Phases 34-37 (Release Readiness — documentation currency audit, mdBook currency, rustdoc zero-warning bar & examples currency, the crate release) — operator-instructed pre-tag work, not corpus-sourced. |
| **Treasurer Spend Governance** | 38-51 | ✅ **Shipped v0.11.0 (2026-10-27)** — [archive](milestones/v0.11.0-ROADMAP.md). Tag `v0.11.0` on merge commit `70657919` (2026-10-26, release run `40396108246`), all 12 publishable crates on crates.io at `0.11.0` — one tag, no patch needed; see MILESTONES.md. Phases 38-45 complete by 2026-10-12; Phases 48-51 (and the inserted 50.1) added 2026-10-12..19 and complete by 2026-10-23; Phases 46-47 complete 2026-10-24/26; all 15 phases closed 2026-10-27 | Forward work — not ingest-derived. Sourced from `.project/Milestone_14-Treasurer/` (overview + Epic 1 PRD `prd-treasurer-spend-governance.md`, R1-R6), the supporting scope in PROJECT.md *Current Milestone*, and `.planning/research/SUMMARY.md` (2026-09-24). Operator-confirmed full governance (per-tenant + per-API-key), 2026-09-24. Extended 2026-10-12 with Phase 48 (Base Entity Rename) and 2026-10-14 with Phase 49 (Downstream Adoption of v0.10.1, from the web3sec handoff), both sequenced before Phases 46-47; extended again 2026-10-14 with Phase 50 (Provider Parity & Configuration-Driven Model Swap, from the second web3sec handoff), also sequenced before Phases 46-47; extended again 2026-10-19 with Phase 50.1 (Consumer-Surface Readiness for v0.11.0, inserted from the fourth web3sec handoff), sequenced after Phase 50 and before Phase 51. |
| **Dogfood Cleanup** | 52-58 | ✅ **Shipped v0.11.1 (2026-11-06)** — [archive](milestones/v0.11.1-ROADMAP.md). Annotated tag `v0.11.1` on merge commit `251303bcd` (release PR #64; run `42304251278`), all 12 publishable crates on crates.io at `0.11.1` on one tag; milestone audit `passed`; closed 2026-11-07 — see MILESTONES.md. Phases 52-55 complete 2026-10-30..11-02, 56-57 by 2026-11-05, 58 on 2026-11-06; integer phases only, no insertion, no extension | Forward work — not ingest-derived. Sourced from `.project/v0.11.1/` (`01-carried-gaps-inventory.md` rows A1…G4, `02-dogfood-findings-log.md` entries DF-nn, `03-suggestions-and-scoping.md`) and PROJECT.md *Current Milestone*. Cleanup and bug-fix only: no new ports, adapters or HTTP routes except where a security fix needs one; stubs are fenced, not finished. Phase 56's detailed scope is filled from the findings log once the maintainer's runs and the web3sec return arrive. |
| **Hardening, Provider Completion and Local Embeddings** | 59-71 | 🚧 **In progress (v0.12.0, opened 2026-12-02)** — 13 phases, 92 requirements; a minor release by owner decision: the deliberate semver breaks (`LlmConfig.zai`, `RunStatusValue::Cancelled`, the base-layer removals) are each registered in `MIGRATION.md` §12.2 with a mirrored allowlist entry, and the MSRV raise 1.88 → 1.94 is stated for consumers | Forward work — not ingest-derived. Sourced from the 47 pending todos in `.planning/todos/pending/` (33 addressed to `v0.12.0 Phase 1` by the Phase 58 re-home register), PR #68 (`feature/local-embeddings`), `.planning/research/SUMMARY.md` (2026-12-02) and PROJECT.md *Current Milestone*. Owner decisions taken at scoping (2026-12-02): MSRV 1.94, base-layer Option C, PR #68 lands Linux-only with the researched gaps closed, vision / `response_format` / reasoning summaries / local `token_count` in scope, `chrono-tz` replacement a timeboxed spike. Phase order follows the research dependency chain: decisions and gate repair first (59), then `rmcp` (60), the durable-runtime fixes (61) and base-layer retirement (62), then `sqlx` + MSRV (63), `utoipa` and the register close-out (64), and local embeddings on the settled lockfile (68); the provider track (z.ai 65, Responses wire 66, registry and reasoning budget 67) runs from Phase 59 in parallel with the dependency chain; the hygiene backlog is split by theme (69, 70) rather than carried as one phase; release last, rehearsed on an rc tag (71). |

**The ingest is complete.** All 263 documents in `.project/` are covered — 199 classified across
five runs and 64 `tasks-*.md` measured deterministically by `intel/task-completion-state.md`. There
is no run 6. The *Roadmap Extension Protocol* at the end of this file still governs any future
addition, but nothing is pending.

Milestone numbering follows the **directory / task-list numbering**. Four source milestones number
themselves differently — the M4-M6 overviews use refactoring tiers ("Milestone 1/2/3"), the M3
release notes assign Epics 19-23 to four M2 features, and the M7 overview titles itself
"Milestone 4" — and none of those labels is used as a key anywhere in this file (VERIFY-03,
ARCH-02, HARD-04). **The protocol predicted a fifth instance in run 5; run 5 found none, and
ORCH-05 records the prediction closed.**

## Phases

**Phase Numbering:**

- Integer phases (1, 2, 3): Planned milestone work
- Decimal phases (2.1, 2.2): Urgent insertions (marked with INSERTED)

Decimal phases appear between their surrounding integers in numeric order.

<details>
<summary>✅ <strong>Milestone 1 close-out (Phases 1-4)</strong> — SHIPPED v0.7.1 2026-08-04 · 38 plans, 25/25 requirements</summary>

- [x] **Phase 1: Ground Truth & Decision Records** - Verify the planning record against shipped v0.7.0 code and record one answer per competing variant pair (completed 2026-07-31)
- [x] **Phase 2: Functional Gap Closure** - Finish the residual Milestone-1 functionality and apply the recorded definitions in code (completed 2026-08-01)
- [x] **Phase 3: Verification Depth** - Make coverage, error-path testing and performance baselines real and measured (completed 2026-08-02)
- [x] **Phase 4: Release Coherence** - One version, one edition, defensible dependencies, reviewed docs, green gate suite (completed 2026-08-03)

Full detail: [`milestones/v0.7.1-ROADMAP.md`](milestones/v0.7.1-ROADMAP.md) ·
Audit: [`milestones/v0.7.1-MILESTONE-AUDIT.md`](milestones/v0.7.1-MILESTONE-AUDIT.md) ·
Phase artifacts: `milestones/v0.7.1-phases/`

</details>

<details>
<summary>✅ <strong>v0.8.0 — Milestone 2-12 close-out &amp; Provider Expansion (Phases 5-17)</strong> — SHIPPED 2026-08-24 · 149 plans, 65/65 requirements</summary>

**Milestone 2-3 close-out**

- [x] **Phase 5: Milestone 2-3 Ground Truth** - Record what Epics 11-24 actually shipped, verify the three unverified blocks, and fix the epic-numbering defect at its source (completed 2026-08-05)
- [x] **Phase 6: Verified Gap Closure** - Close the one verified defect plus whatever Phase 5 proves genuinely outstanding (completed 2026-08-05)

**Milestone 4-6 close-out**

- [x] **Phase 7: Workspace Ground Truth & Recorded Answers** - Record what the refactor milestones actually shipped, correct the five positions the code contradicts, and answer the four variant pairs and two policy questions (completed 2026-08-06)
- [x] **Phase 8: Verified Defect Closure** - Fix the five defects verification proved open: the broken API-surface CI job, missing deprecations, disabled port doctests, leaked CLI dependencies, and duplicate `TokenUsage` (completed 2026-08-07)

**Milestone 7-8 close-out**

- [x] **Phase 9: Release & Security Gate Integrity** - Reconcile the four divergent RustSec exception sets before the 2026-09-30 expiry, settle the licence posture, and close the three small release-gate defects (completed 2026-08-08)
- [x] **Phase 10: Milestone 7-8 Ground Truth & Recorded Account** - Record what production hardening and facade cleanup actually delivered, make the 2026-06-04 reconciliation authoritative, and answer the three architecture questions the documents left ambiguous (completed 2026-08-08)
- [x] **Phase 11: Facade Residue & Deferred Register Disposition** - Give each of the five deferred items and both deliberately removed features a decision, and triage the Milestone 9 candidate list (completed 2026-08-09)

**Milestone 9-12 + Deferred-QA close-out**

- [x] **Phase 12: Supply-Chain Gate Integrity** - Delete the duplicate audit job that falsifies a completed milestone's success metric, and give every advisory suppression an owner and a date (completed 2026-08-10)
- [x] **Phase 13: Milestone 9-12 Ground Truth & Recorded Account** - Record what the orchestrator, release-automation, documentation and Web API milestones delivered, and turn two recorded defaults into decisions (completed 2026-08-10)
- [x] **Phase 14: API Contract Truthfulness** - Make every capability the project advertises through an interface one it actually has — the token mechanism, the multi-replica store, and the LLM capability flag (completed 2026-08-12)
- [x] **Phase 15: Coverage & CI Quality Gates** - Build the quality gates Deferred-QA Epic 25 specified and nobody started, then close the coverage register those gates measure (completed 2026-08-13)
- [x] **Phase 16: Documentation Currency & the Architecture Gap** - Settle Milestone 11's fourteen content-currency files by content, and decide whether the 311-line architecture document is archive or deliverable (completed 2026-08-24)

**Provider Expansion** — first forward work beyond the ingest (added 2026-08-15)

- [x] **Phase 17: Additional LLM Provider Adapters** - Decide which additional providers qualify against recorded criteria, then ship each survivor as a feature-gated adapter meeting the full `LlmPort` contract (completed 2026-08-23)

Full detail: [`milestones/v0.8.0-ROADMAP.md`](milestones/v0.8.0-ROADMAP.md) ·
Audit: [`milestones/v0.8.0-MILESTONE-AUDIT.md`](milestones/v0.8.0-MILESTONE-AUDIT.md) ·
Requirements: [`milestones/v0.8.0-REQUIREMENTS.md`](milestones/v0.8.0-REQUIREMENTS.md) ·
Phase artifacts: `milestones/v0.8.0-phases/`

</details>

<details>
<summary>✅ <strong>v0.9.0 Security Tooling (Phases 18-21)</strong> — SHIPPED 2026-09-01 · 25 plans, 20/20 requirements</summary>

- [x] **Phase 18: Rust SAST — Evaluate and Adopt CodeQL** - Prove a Rust-capable SAST actually analyses this tree before adopting it, then wire it as a non-blocking scan and only afterwards as a required check (completed 2026-08-25 — verdict: disqualified at CodeQL 2.26.3, retained advisory-only)
- [x] **Phase 19: crates.io Trusted Publishing — Replace the Long-Lived Registry Token** - Exchange the standing `CARGO_REGISTRY_TOKEN` secret for OIDC-issued ephemeral publish tokens, prove the new path works before revoking the old credential, and record the per-crate trust configuration the eleven-crate workspace needs (completed 2026-08-28)
- [x] **Phase 20: Release Pipeline Recovery — Idempotent Re-Runs and a Pre-Publish Gate** - Make a re-run on the same tag the supported way to finish a half-published release, refuse to publish until tag, manifest versions, changelogs and the tagged commit's CI conclusion agree, and write the stuck-halfway runbook including a yank policy (completed 2026-08-30)
- [x] **Phase 21: Release Artifacts — Curated Release Notes and Attached Distributables** - Build the release body from the curated `CHANGELOG.md` section instead of a commit log, and make the attached distributables real: binaries that actually compile under the features their targets require, an image bound to the release by digest, and verifiable checksums (completed 2026-09-01)

Full detail: [`milestones/v0.9.0-ROADMAP.md`](milestones/v0.9.0-ROADMAP.md) ·
Audit: [`milestones/v0.9.0-MILESTONE-AUDIT.md`](milestones/v0.9.0-MILESTONE-AUDIT.md) ·
Requirements: [`milestones/v0.9.0-REQUIREMENTS.md`](milestones/v0.9.0-REQUIREMENTS.md) ·
Phase artifacts: `milestones/v0.9.0-phases/`

</details>

<details>
<summary>✅ <strong>v0.10.0 Durable Agent Execution Runtime (Phases 22-37.1)</strong> — SHIPPED 2026-09-23 · 231 plans (228 executed, 3 superseded), 88/89 requirements (SHIP-05 superseded by SHIP-06) · released to crates.io as <code>0.10.1</code></summary>

- [x] **Phase 22: Battlefield State & Superstep Engine** - Typed shared state, cyclic superstep execution, and automatic per-superstep checkpointing that resumes with zero re-execution after a crash (completed 2026-09-02)
- [x] **Phase 22.1: Engine readiness defect and MSRV follow-up (INSERTED)** - Fix the BUG-03 cycle-bootstrap starvation and BUG-04 resume-frontier defects, complete the graph fingerprint, raise the MSRV floor to a measured 1.88, and seal G-22-1 on whole-run CI evidence (completed 2026-09-03)
- [x] **Phase 23: Control Flow — Dynamic Routing, Fan-Out & Subgraphs** - Directive-based routing, Muster dynamic fan-out, nested Battalion subgraphs, LLM-evaluated routing, and the BUG-01 fail-closed fix (completed 2026-09-04)
- [x] **Phase 24: Pause/Resume, History & Graceful Shutdown** - Indefinite Parley pauses, typed resume validation, an inspectable/forkable Chronicle, graceful shutdown, and Thread endpoints over HTTP (completed 2026-09-05)
- [x] **Phase 25: Node-Level Fault Tolerance** - Typed error transience, per-node Aegis retry, wall/idle timeouts, typed compensation handlers, provider fallback, and node result caching (completed 2026-09-06)
- [x] **Phase 26: Agent Runtime Enhancements** - Execution middleware chain, context-window management, cross-session Vault memory, structured output, provider conformance close-out, and a one-line reasoning agent (completed 2026-09-07)
- [x] **Phase 27: Platform API** - Durable background runs on a worker pool, Parley/streaming integration, versioned assistants, and API-managed schedules/webhooks (completed 2026-09-08)
- [x] **Phase 28: Observability & Tooling** - Machine-consumable trace stream, OTel/log/SSE consumers, graph/run visualization, and the paladin-eval regression harness (completed 2026-09-09)
- [x] **Phase 29: Program Gates & Release** - Complete MIGRATION.md, proven backward compatibility, the program acceptance audit, and a releasable v0.10.0 (completed 2026-09-10)
- [x] **Phase 30: Token-Economy Vocabulary & Commissary Anchoring** - Record the units-plain / roles-medieval vocabulary rule, anchor `Commissary` with an ADR and an mdBook page, reserve `Treasurer` with its downstream guardrail, document the four `max_tokens` meanings, purge the orphan `Quartermaster` references, and record the clean-break versioning decision as an ADR (docs only) (completed 2026-09-14)
- [x] **Phase 31: Lossless Token Accounting** - Carry the full `TokenUsage` prompt/completion split (plus optional cache/reasoning fields) from the LLM port to `RunFinished` and a herald, remove the `from_total` zeroing from the battalion path, and prove streaming usage parity per adapter (keystone; breaking) (completed 2026-09-15)
- [x] **Phase 32: Unified Token Primitives** - One counting contract (`TokenCounterPort::is_exact`, `Commissary::new` drops `is_exact_counter`, legacy `TokenCounter`/`TokenCounterFactory` retired) and one shared context-window resolver with a strict mode consumed by both `HistoryTrimmer` and `Commissary` (breaking) (completed 2026-09-16)
- [x] **Phase 33: Commissary In-Tree Adoption** - Route RAG truncation through `Commissary::dispense` with shed records and a truncation marker, closing the last silent-truncation path with an integration-tested production caller, then re-seal the Phase 29 release gates on the final commit (completed 2026-09-16)
- [x] **Phase 34: Documentation Currency Audit** - Audit the mdBook, the rustdoc corpus and the `examples/` / `doc-examples` programs against everything Phases 22-33 changed (and anything v0.9.0 left unwritten), producing one classified gap inventory that scopes Phases 35-36 (read-only; no docs change) (completed 2026-09-17)
- [x] **Phase 35: mdBook Currency** - Close every mdBook gap the Phase 34 inventory records so the book describes the v0.10.0 tree — new pages where a capability shipped without one, corrected pages where the API or vocabulary changed, and `mdbook build` + linkcheck green (completed 2026-09-17)
- [x] **Phase 36: Rustdoc Zero-Warning Bar & Examples Currency** - Take `cargo doc --workspace --no-deps` from 73 carried warnings to zero so CI's "Check documentation" step is green, resolve the 14 `--all-features` intra-doc links, and bring every `examples/` and `doc-examples` program current with the Phase 22-33 API (completed 2026-09-18)
- [x] **Phase 36.1: Deferred Items Closure (INSERTED)** - Every deferred item Phases 30-35 recorded and left unowned is closed in the tree or explicitly dispositioned before v0.10.0 ships — the Phase 31/32/34/35/36 registers, ledger rows 36-38 and the two pending todos are walked item by item, and `WINDOWS.md` agrees with the registers (`open_count: 0`) (completed 2026-09-18)
- [x] **Phase 37: v0.10.0 Crate Release** - Re-seal the Phase 29 release gates on the post-documentation final commit, merge to `main`, cut the `v0.10.0` tag through `release.yml`, and confirm every publishable crate is on crates.io at `0.10.0` (completed 2026-09-22)
- [x] **Phase 37.1: v0.10.1 Patch Release (INSERTED)** - Correct the partial `v0.10.0` publish with a `0.10.1` patch release through the same pipeline: fix the two defects that broke `v0.10.0` (`paladin-battalion`'s forward-pointing versioned dev-dependencies and the `create-or-reuse-release.sh` `EPIPE` race), add a per-crate publish-order gate that fails on the `1d4a9724` tree, and confirm every publishable crate is on crates.io at `0.10.1` (completed 2026-09-23)

Full detail: [`milestones/v0.10.0-ROADMAP.md`](milestones/v0.10.0-ROADMAP.md) ·
Audit: [`milestones/v0.10.0-MILESTONE-AUDIT.md`](milestones/v0.10.0-MILESTONE-AUDIT.md) ·
Requirements: [`milestones/v0.10.0-REQUIREMENTS.md`](milestones/v0.10.0-REQUIREMENTS.md) ·
Phase artifacts: `milestones/v0.10.0-phases/`

</details>

<details>
<summary>✅ <strong>v0.11.0 Treasurer Spend Governance (Phases 38-51)</strong> — SHIPPED 2026-10-27 · 174 plans, 63/66 requirements (ADOPT-01…03 superseded by the owner's 2026-10-14 scope cut) · released to crates.io as <code>0.11.0</code> on one tag</summary>

- [x] **Phase 38: Design Seams & Pricing/Cost Producer** - Record the mid-run enforcement attachment point and the ledger balance model, then ship an operator-configured price table and a fixed-point cost function that reaches `ExecutionMetadata.cost_estimate` (completed 2026-09-26)
- [x] **Phase 39: Spend Ledger** - A `TreasuryLedgerPort` with in-memory, SQLite and Postgres adapters behind one contract suite, reserve-then-settle draws, idempotent settlement, and queryable spend (completed 2026-09-28)
- [x] **Phase 40: Tenant Identity & Run-Read Scoping** - Map API keys to tenants on the `Principal`, attribute every run to its submitting principal, and scope every run-read route to the calling principal (completed 2026-09-30)
- [x] **Phase 41: Admission-Time Allowance Enforcement** - Rolling-period allowances with an optional lifetime cap, refused at admission when exhausted, with a non-blocking warn-threshold notice (completed 2026-10-12)
- [x] **Phase 42: Mid-Run Halt & SSE Terminal Status** - A resumable, checkpoint-preserving halt when an in-flight run's next draw would overspend, on both the engine and agent-loop paths, plus the SSE `done`/`Cancelled` fix (completed 2026-10-07)
- [x] **Phase 43: Rate Pacing** - In-process and Redis-shared 429 back-off with jitter, a distributed cache-stampede lock, and safe degradation when Redis is unavailable (completed 2026-10-09)
- [x] **Phase 44: Legacy Clean-Break Removal** - Remove legacy Battalion `RetryPolicy`/`ErrorStrategy`/`NodeError`/timeouts and `PaladinError::LlmError(String)`, migrating the last string-matching retry check to the typed taxonomy (completed 2026-10-11)
- [x] **Phase 45: RustFS Swap & Platform/Observability Deviations** - Replace MinIO with RustFS across dev/test and CI, wire SSE/webhook emission for legacy `Runnable::Agent` runs, and close the tracing-overhead gap (completed 2026-09-30)
- [x] **Phase 46: Docs Currency & Hygiene** - Close the v0.10.0 audit's docs fixes, publish the Treasurer mdBook page and migration guide, reconcile Nyquist validation, and dispose of the three v2 debt lines (completed 2026-10-24)
- [x] **Phase 47: v0.11.0 Crate Release** - Tag and publish v0.11.0: all 12 crates on crates.io, CHANGELOG and MIGRATION complete, publish-order gate green (completed 2026-10-26)
- [x] **Phase 48: Base Entity Rename** - Rename the base-layer entity wrapper `Node<T>` → `Entity<T>` (payload field `node` → `data`; clean break under a Phase-48-only X-03 supersession, or a one-release deprecated alias — decided at discuss; serde alias for persisted JSON), disposition the unused base-layer items, and reserve "node" for the graph sense only — **executes before Phases 46 and 47** (added 2026-10-12, after Phase 44 sealed) (completed 2026-10-14)
- [x] **Phase 49: Downstream Adoption of v0.10.1 (web3sec Consumer Bump)** - Scope cut to its Paladin-side half on 2026-10-14 (owner decision): the compile-only consumer-surface muster and the `MIGRATION.md` library-consumer note landed (plans 49-01..03); the consumer bump itself (ADOPT-01..03) is superseded by one web3sec move straight to `v0.11.0` after Phases 50 and 51 (todo `2026-10-14-web3sec-single-bump-to-v0-11-0.md`) (completed 2026-10-14)
- [x] **Phase 50: Provider Parity & Configuration-Driven Model Swap** - Make any Paladin agent movable between the nine LLM providers by changing configuration only, or fail the build early naming the provider, model and parameter: fix the OpenAI adapter's empty user message, model parameter support per provider *and* per model (ADR amending 0004), config-driven provider construction through a public library API with all nine adapter/config pairs exported from the facade, a dated per-model profile registry feeding Commissary, response/error parity (empty output, typed refusal, usage cap, cache-write, reasoning text, stop sequences), per-step models in fallback chains, and all nine adapters in the conformance suite, live smoke and an mdBook "Switching providers" page — **executes after Phase 49, before Phases 46 and 47** (added 2026-10-14 from the second web3sec handoff) (completed 2026-10-19)
- [x] **Phase 50.1: Consumer-Surface Readiness for v0.11.0 (INSERTED)** - Close the six consumer-surface gaps web3sec's pre-measured bump found before the tag: the Aegis family (`Aegis`, `ErrorHandlerSpec`, `TimeoutPolicy`, `StateDelta`, `NodeError`, `NodeErrorSource`, `TimeoutKind`, `NodeId`, `Transience`) nameable through the `paladin` facade so MIGRATION §9.8 DR-1/2/8/9 compile without `paladin-ai-core`; one `new(..)` shape across the nine `*Config` types plus `with_timeout_seconds` (and `with_base_url`) on the shared knob builders as a registered clean break; the consumer-surface muster extended to everything the consumer actually uses with a red proof; four §9.8 gaps closed (pre-`v0.10.0` P31/P32/P33 pointers, the loss of in-adapter 429 retry and the Cadence recipe, decorator `model_profile` forwarding, the adapter-wide context window following the seeded default model); a facade-reachable pacing-only composition path; and seeds for `claude-opus-4-8` / `deepseek-v4-pro` under the seed rule — **executes after Phase 50, before Phase 51** (inserted 2026-10-19 from the fourth web3sec handoff; owner decision 2026-10-18) (completed 2026-10-20)
- [x] **Phase 51: Adjustable Reasoning Effort** - One provider-neutral `ReasoningEffort` setting per request, per agent and per provider that every adapter translates exactly to its vendor's native wire form (compile-enforced per compat preset, model-aware in the native adapters, levels read from Phase 50's model-profile registry) or refuses loudly before the HTTP call with a new additive `LlmError::UnsupportedParameter`; a silent-no-op regression test for Kimi, requested and effective effort on the response and trace stream, `Budget(n)` validated against vendor bounds and `max_tokens`, live per-vendor proof that the effort field is parsed, an ADR amending 0004 and an mdBook "Reasoning effort" page — **executes after Phase 50.1, before Phases 46 and 47** (added 2026-10-14 from the third web3sec handoff; resequenced behind the inserted Phase 50.1 on 2026-10-19 so it plans against the harmonised `*Config::new` shape; the handoff read `v0.10.1`, the feature ships in v0.11.0) (completed 2026-10-23)

Full detail: [`milestones/v0.11.0-ROADMAP.md`](milestones/v0.11.0-ROADMAP.md) ·
Audit: [`milestones/v0.11.0-MILESTONE-AUDIT.md`](milestones/v0.11.0-MILESTONE-AUDIT.md) ·
Requirements: [`milestones/v0.11.0-REQUIREMENTS.md`](milestones/v0.11.0-REQUIREMENTS.md) ·
Phase artifacts: `milestones/v0.11.0-phases/`

</details>

<details>
<summary>✅ <strong>v0.11.1 Dogfood Cleanup (Phases 52-58)</strong> — SHIPPED 2026-11-06 · 84 plans, 52/53 requirements (FIXES-04 re-homed to the next minor by decision) · released to crates.io as <code>0.11.1</code> on one tag · milestone audit <code>passed</code> · closed 2026-11-07</summary>

*Goal: close the security, correctness, release-process and first-run gaps v0.11.0 left behind, plus whatever dogfooding v0.11.0 surfaces, so the `v0.11.1` tag ships with `WINDOWS.md` `open_count: 0` and a milestone audit that reads `passed` rather than `tech_debt`. Cleanup only: no new features, and no new ports, adapters or HTTP routes except where a security fix needs one. If Phase 53's decision point forces a persisted or public-surface break, the milestone version becomes `v0.12.0` and every `0.11.1` below reads `0.12.0`.*

- [x] **Phase 52: CI & Release Pipeline Repair** - Re-pin the semver gate to the published `0.11.0` baseline so it checks something, drop the crate-wide allows, run the migration-allowlist, end-to-end and publish-dry-run gates before merge, fix the release-body argv cap, and clear the CodeQL, issue #41 and publish-order carry-overs (completed 2026-10-30)
- [x] **Phase 53: Tenant Isolation Closure** - One visibility gate for every `/v1/threads/*` route, run submission and fork refusing a foreign tenant's thread, tenant-checked job reads and cancel, redacted run-row errors, and a boot-time refusal when a configured Treasurer is not attached to the worker pool (the only S1 cluster; records the patch-versus-`v0.12.0` decision) (completed 2026-10-31)
- [x] **Phase 54: First-Run Usability** - Refuse unexpanded `${VAR}` HTTP auth keys at boot and make the examples honest, bring every install snippet, version line and `k8s/` label to the current release behind a `check-version-strings` gate, and fix the changelog, ADR, count and API-surface-snapshot nits a new user trips on (completed 2026-11-01)
- [x] **Phase 55: Correctness Fixes, Test Hygiene & Lint Bar** - No `todo!()` reachable in a published crate (held by a grep guard), the unfinished content/base-layer items each given a keep/fence/remove decision, the Failed-vs-Halted, `Cancelled`, `claude-opus-4-8` seed and unpriced-model-warning fixes, hermetic and non-flaky tests, and a warning-free lint and rustdoc bar with the eight crate-level rustdoc allows removed (completed 2026-11-02)
- [x] **Phase 56: Dogfood Findings** - Triage the maintainer's runs, the web3sec return and two deliberate walk-throughs into the findings log, disposition every `DF-nn`, and fix every promoted S1/S2 finding before the tag (detailed scope is unknown today and is filled from `.project/v0.11.1/02-dogfood-findings-log.md`) (completed 2026-11-04)
- [x] **Phase 57: Register Hygiene Close-Out** - `WINDOWS.md` at `open_count: 0`, zero undispositioned review warnings across Phases 38-51, SUMMARY frontmatter and debug sessions reconciled, the Phase 40 judgment-tier read recorded, and the three `zip` RustSec exceptions re-checked, so the audit can read `passed` (completed 2026-11-05)
- [x] **Phase 58: Crate Release** - Lockstep version bump held by the gate, `MIGRATION.md` consumer statement, a pre-tag milestone audit that reads `passed`, and the `v0.11.1` tag through `release.yml` with no manual step and all twelve crates on crates.io (completed 2026-11-06)

**v0.11.1 exit criteria (the milestone's definition of done — carried by Phase 58 and re-read at the tag): all six met at the tag, re-read in `58-READY-TO-CLOSE.md` and `58-VERIFICATION.md`:**

- `WINDOWS.md` reads `open_count: 0` — every row fixed, waived with a reason, or re-homed with an owner and a date (the v0.10.0 Phase 36.1 bar that v0.11.0 did not meet).
- The milestone audit reads `passed`, not `tech_debt`.
- Zero undispositioned review warnings across Phases 38-51 (today: Phase 40's WR-01…04 and IN-04).
- `v0.11.1` ships end to end through `release.yml` with no manual step (no changelog condensation, no hand-run publish), and the semver job reports a non-zero check count.
- `README.md`, the `docs/src` install snippets, the `k8s/` labels and `openapi.json` all read `0.11.1`, enforced by a gate rather than a sweep.
- Every finding in `.project/v0.11.1/02-dogfood-findings-log.md` has a disposition (in, out with a reason, or duplicate); none is `open` at the tag.

</details>

**🚧 v0.12.0 Hardening, Provider Completion and Local Embeddings (Phases 59-71) — in progress**

*Goal: clear everything v0.11.1 deferred and ship `v0.12.0`. Close the RustSec register through three dependency majors (`rmcp`, `sqlx` with an MSRV raise to 1.94, `utoipa`) behind gates that can finally fail, fix the durable-runtime outcome-loss and refund defects, retire the unfinished base layer, finish z.ai as a full provider and add the OpenAI Responses wire for the pro tier, land the offline local embedder from PR #68 on the settled lockfile, and publish all twelve crates after an rc rehearsal. No new crates and no provider SDKs. The deliberate semver breaks are `LlmConfig.zai`, `RunStatusValue::Cancelled` and the base-layer removals; each is registered in `MIGRATION.md` §12.2 and the mirrored allowlist before it lands.*

- [x] **Phase 59: Owner Decisions & Gate Repair** - Record the MSRV, `chrono` / `chrono-tz` and `rmcp` pin decisions as ADRs, stand up `MIGRATION.md` §12.2, repair every gate script that passes silently (migration allowlist, findings log, crate-wide-allow mirror, release-body writes, advisory register, MSRV literal, semver baseline re-pin, key-shape and credential probes), and re-date or retire the twelve exception rows that lapse on 2026-12-31 (completed 2026-12-03)
- [x] **Phase 60: rmcp 3 Migration** - Move the Arsenal MCP client to `rmcp` 3.12.x, cut off an endless response body, stop a credential header following a redirect, and delete the two `rmcp` exception rows (the one live advisory exposure) (completed 2026-12-04)
- [x] **Phase 61: Durable-Runtime Correctness** - Keep a run's outcome across a redelivery with at most one execution and one settlement, stop a dropped admission refunding a run that commits, settle the fence-marker TTL cap, de-flake the cancel and treasury tests, and add `RunStatusValue::Cancelled` (completed 2026-12-07)
- [x] **Phase 62: Base-Layer Retirement** - Retire `Field` and `element` and the fenced content repositories (Option C), keep `CollectionType` / `Item` and the two versioning services, rename the entity-sense identifiers, and guard the retired names against return (completed 2026-12-07)
- [x] **Phase 63: sqlx 0.9 & MSRV 1.94** - Raise the MSRV to 1.94 everywhere it is written and move `sqlx` to 0.9 with `libsqlite3-sys` floored, proving a SQLite database created on 0.8.6 still opens and migrates (completed 2026-12-08)
- [x] **Phase 64: utoipa Trio & Advisory Register Close-Out** - Land `utoipa` 6 / `utoipa-axum` 0.3 / `utoipa-swagger-ui` 10 with a reviewed spec diff, retire the `zip` rows, dispose of `chrono` and `chrono-tz`, clear the unsound-crate warnings and OSV alerts, and reach `make security` green with no interim exception (completed 2026-12-09)
- [x] **Phase 65: z.ai Full Provider** - Configure z.ai through `llm.zai`, put it in the swap matrix, map its finish reasons and quota 429s, document it as a full provider, and seed its model table from a dated live probe (operator-gated) (completed 2026-12-10)
- [x] **Phase 66: OpenAI Responses Wire** - Serve OpenAI pro-tier models through the existing adapter over the Responses wire (`generate` and `generate_stream`), charged exactly once and never retried after a timeout, with existing chat requests byte-identical and pro rows seeded from a dated live probe (operator-gated) (completed 2026-12-12)
- [x] **Phase 67: Model Registry, Pricing & Reasoning Budget** - Sweep retired `gpt-4` ids and guard them with a registry-membership check, report unpriced node models at graph registration, and add an operator reasoning-budget policy whose default changes no request (completed 2026-12-14)
- [x] **Phase 68: Local Embeddings (PR #68)** - Land the offline `LocalEmbeddingAdapter` on the settled lockfile behind an off-by-default feature, with typed permanent setup errors, a documented Linux-only setup recipe, `token_count` and truncation signalling, and a recorded real-weights run (completed 2026-12-15)
- [x] **Phase 69: Credential & Config Hygiene** - Move the News API key out of the URL, refuse placeholder and wiped Treasurer webhook secrets, keep admin keys off worker pods, sanitise `s3_error_code`, correct the onboarding success message, and resolve the env-mutation test races and feature-stub TODOs (completed 2026-12-24)
- [ ] **Phase 70: CI Evidence & Documentation Currency** - Settle the Codecov upload and walk the bare-host coverage path, inventory every `#[ignore]`, and make the docs name only the features, variables and wording the code supports
- [ ] **Phase 71: Crate Release** - Close or re-home every pending todo, rehearse on a `v0.12.0-rc.N` tag with all twelve crates publishing, then tag `v0.12.0` and read all twelve crates back from crates.io

**v0.12.0 ordering and parallelism** (each phase's `Depends on` line below is authoritative; numeric order is one valid execution order):

- Phase 59 gates everything: no other phase starts before its ADRs and gate repair land.
- Phases 60, 61, 62, 65 and 69 each need only Phase 59 and may run in parallel. Phases 61 and 62 can both touch `paladin-storage` (if FIXES-07 adds a port operation), so their merges are ordered even when their work overlaps.
- Dependency chain: 60, 61 and 62 → 63 (`sqlx` + MSRV) → 64 (`utoipa` and the register close-out) → 68 (local embeddings, so its lockfile resolves once on the settled graph).
- Provider track: 65 → 66 → 67. It runs alongside the dependency chain, and Phase 68 may run alongside it too.
- Phase 70 needs 67, 68 and 69; Phase 71 needs 70.

**v0.12.0 human and operator gates** (kept inside their phases; code that can be built without the key or the human is not held for it):

- Phase 59, GATE-07: the required-check context rename needs the maintainer's ruleset edit, sequenced so no pull request is blocked.
- Phase 65, ZAI-05: a dated live probe with a real `ZAI_API_KEY` (ADR-0061).
- Phase 66, RESP-09: a dated live probe with an OpenAI key that has pro-tier access, under a spend ceiling (ADR-0061); the pro ids fail closed on pricing until it is recorded.
- Phase 68, EMBED-10: a human-run real-weights embedding run (the real ONNX path never runs in CI).
- Phase 70, CIREL-11 and CIREL-12: the Codecov credential decision and the bare-host coverage walk.
- Phase 71, SHIP-12 and the merge, the rc tag and the release tag: maintainer acts.

**v0.12.0 exit criteria (the milestone's definition of done — carried by Phase 71 and re-read at the tag):**

- `make security` and `scripts/check-advisory-register.sh` pass with none of the seven interim exceptions added 2026-11-20, and no exception row lapses unreviewed.
- Every deliberate break has a `MIGRATION.md` §12.2 row and a mirrored allowlist entry, and the semver job against the published `0.11.1` reports a non-zero check count.
- No model row is seeded from vendor documentation: z.ai and pro-tier rows exist only if a dated live probe backs them (ADR-0061), otherwise they fail closed.
- Every pending todo is closed or re-homed with an owner, and the section-11 sign-off boxes are ticked or noted as superseded.
- `v0.12.0` was rehearsed on a `v0.12.0-rc.N` tag, and all twelve publishable crates are on crates.io at `0.12.0` through Trusted Publishing, read back from the registry, with coverage at or above the 82 % floor.

## Phase Details

*Phases 1-4 are archived in [`milestones/v0.7.1-ROADMAP.md`](milestones/v0.7.1-ROADMAP.md).
Phases 5-17 — every phase of the v0.8.0 milestone, with their full goals, success criteria,
amendment banners and per-plan checklists — are archived in
[`milestones/v0.8.0-ROADMAP.md`](milestones/v0.8.0-ROADMAP.md), together with
[`v0.8.0-REQUIREMENTS.md`](milestones/v0.8.0-REQUIREMENTS.md) and
[`v0.8.0-MILESTONE-AUDIT.md`](milestones/v0.8.0-MILESTONE-AUDIT.md). Phases 18-21 — the v0.9.0
Security Tooling milestone — are archived in
[`milestones/v0.9.0-ROADMAP.md`](milestones/v0.9.0-ROADMAP.md), together with
[`v0.9.0-REQUIREMENTS.md`](milestones/v0.9.0-REQUIREMENTS.md) and
[`v0.9.0-MILESTONE-AUDIT.md`](milestones/v0.9.0-MILESTONE-AUDIT.md). Phases 22-37.1 — the
v0.10.0 "Durable Agent Execution Runtime" milestone, including the Token Economy and Release
Readiness extensions and the three inserted phases — are archived in
[`milestones/v0.10.0-ROADMAP.md`](milestones/v0.10.0-ROADMAP.md), together with
[`v0.10.0-REQUIREMENTS.md`](milestones/v0.10.0-REQUIREMENTS.md) and
[`v0.10.0-MILESTONE-AUDIT.md`](milestones/v0.10.0-MILESTONE-AUDIT.md). Phases 38-51 — the
v0.11.0 "Treasurer Spend Governance" milestone, including the four consumer-driven phases added
mid-milestone and the inserted Phase 50.1 — are archived in
[`milestones/v0.11.0-ROADMAP.md`](milestones/v0.11.0-ROADMAP.md), together with
[`v0.11.0-REQUIREMENTS.md`](milestones/v0.11.0-REQUIREMENTS.md) and
[`v0.11.0-MILESTONE-AUDIT.md`](milestones/v0.11.0-MILESTONE-AUDIT.md). Phases 52-58 — the
v0.11.1 "Dogfood Cleanup" milestone, the first with no inserted or added phase — are archived in
[`milestones/v0.11.1-ROADMAP.md`](milestones/v0.11.1-ROADMAP.md), together with
[`v0.11.1-REQUIREMENTS.md`](milestones/v0.11.1-REQUIREMENTS.md) and
[`v0.11.1-MILESTONE-AUDIT.md`](milestones/v0.11.1-MILESTONE-AUDIT.md) (status `passed`); their phase
directories are under `milestones/v0.11.1-phases/`. Only phases in the current and future milestones are
detailed below, which is what keeps this file a constant size per milestone. Phases 59-71 — the v0.12.0 "Hardening, Provider Completion and Local Embeddings" milestone, in
progress — are detailed below.*

### Phase 59: Owner Decisions & Gate Repair

**Goal**: The decisions this milestone's migrations depend on are on record, and the project's own gates can see, and can fail on, the deliberate breaks and dependency changes that follow, so no later phase lands against a check that passes silently.
**Depends on**: Nothing (first phase of the milestone; v0.11.1 is closed and archived)
**Requirements**: SEC-06, SEC-18, GATE-01, GATE-02, GATE-03, GATE-04, GATE-05, GATE-06, GATE-07, GATE-08, GATE-09
**Success Criteria** (what must be TRUE):

  1. ADRs record the MSRV raise to 1.94, the `chrono` / `chrono-tz` disposition and the `rmcp` version-pin policy, each committed before the phase that depends on it opens.
  2. `MIGRATION.md` has a section 12 with a 12.2 deliberate-break register that `scripts/check-migration-allowlist.sh` reads, and that script fails when the heading is missing or renamed, shown red on a planted defect.
  3. `check-findings-log.sh` fails on a malformed `### DF-` heading and on a vacuous final disposition, the crate-wide-allow mirror detects `warn`, workspace-metadata and non-double-quoted forms, a write failure inside the release-body size-fit functions fails the release run, and an MSRV literal in a manifest, CI job, Dockerfile or doc that disagrees with the workspace value fails the version-string check, each shown red on its own planted defect.
  4. `scripts/check-advisory-register.sh` fails when a locked crate version is already inside the patched range of its exception row and when a row's `review_date` has passed, and each of the twelve rows lapsing on 2026-12-31 is retired or re-dated with a written reason, so the guard is green today and does not turn red for every pull request on 2027-01-01.
  5. The semver job compares against the published `0.11.1` (`SEMVER_BASELINE_VERSION` and the `ci.yml` job name) with the required-check context rename sequenced with the maintainer so no open pull request is blocked, and `check-gates` runs a tracked-tree key-shape scan and a first-log-line credential probe that each fail on a planted defect.

**Plans**: TBD
**Scope notes**:

- Owner decisions taken at scoping (MSRV 1.88 → 1.94, base-layer Option C, PR #68 Linux-only with the researched gaps closed, vision / `response_format` / reasoning summaries / local `token_count` in scope, the `chrono-tz` spike timeboxed) are recorded here, not re-opened. The `rmcp` pin policy is the ADR whose content the research left to the owner: caret with a 3.9.0 floor and a 3.12.x target is the researched recommendation, an exact pin the alternative; the ADR settles it before Phase 60.
- Why the gates come first: `make api-surface` is facade-only and default-features, so it cannot see `LlmConfig.zai`, the base-layer removals, the Responses wire or the feature-gated embedder, and `check-migration-allowlist.sh` currently reads only §11.2 and passes silently when that heading is absent. From here on, `scripts/check-semver.sh --package <published name>` (`paladin-ai-core`, not `paladin-core`) is the review evidence for any public-surface change, and every deliberate break gets a 12.2 row plus a mirrored allowlist entry.
- **Sequencing hazard for GATE-06:** the two `rmcp` exception rows lapse at the milestone start, so the new date check may be red on arrival. The plan either re-dates them with a reason pointing at Phase 60 or lands the guard together with that phase's deletion; it must not land red.
- GATE-09 lands before Phase 63 on purpose: with the literal covered, the MSRV raise cannot leave a manifest, CI, Dockerfile or docs literal behind.
- GATE-07 is a human checkpoint: `Semver Checks (vs v0.11.0)` is a required status context, so renaming the job needs the maintainer's ruleset edit in sequence with the merge. SHIP-14's post-tag re-pin needs the same sequencing again.
- SEC-18 sits here rather than with the migrations because of the calendar: the twelve rows (`rsa`, `tokio-tar`, `lopdf`, two `quick-xml`, `smartstring`, `dotenv`, `fxhash`, `number_prefix`, `rustls-pemfile`, `paste`, `unsafe-libyaml`) lapse 29 days after the milestone opens. Rows that a later phase retires (`rsa`, `paste`) are re-dated now and deleted by the commit that moves the lock; no drive-by migrations to clear the others.

### Phase 60: rmcp 3 Migration

**Goal**: The one advisory with a live exposure is closed: the Arsenal MCP client runs on `rmcp` 3.12.x, a runaway or hostile MCP server cannot exhaust memory, and a credential header cannot follow a redirect to another host.
**Depends on**: Phase 59 (the `rmcp` pin ADR, the register guard and the §12 register for the `MCPClient` row)
**Requirements**: SEC-07, SEC-08, SEC-09
**Success Criteria** (what must be TRUE):

  1. `rmcp` resolves at 3.12.x with a 3.12.0 floor (caret requirement `"3.12"`, ADR-0066), the Arsenal MCP client compiles under `cargo clippy -D warnings`, `cargo check --workspace --all-features --all-targets` is green, and the RUSTSEC-2026-0457 and -0462 exception rows are deleted from all three mirrored files in the same change with `make security` and the register guard passing.
  2. An MCP server that returns an endless response body is cut off at a bounded size, shown by a test against a scripted server, and no custom Streamable HTTP client and no `rmcp` `auth` feature exists in the tree to bypass the library's cap.
  3. An MCP client carrying a credential header does not forward it across a redirect to another origin, shown by a test, and `rmcp` error text is redacted before it is bounded, shown by a test that plants a credential in the error body.

**Plans**: 4 plans

Plans:
**Wave 1**

- [x] 60-01-PLAN.md — Tracer: atomic rmcp 3.12 lock move with the RUSTSEC-2026-0457/-0462 rows deleted, the guard harness retargeted, and an endless-body MCP server cut off at 16 MiB (wave 1)

**Wave 2** *(blocked on Wave 1 completion)*

- [x] 60-02-PLAN.md — Response limits pinned and proven at every SEC-08 edge; two-origin redirect tests and the Paladin-built no-redirect client (D-06) (wave 2)

**Wave 3** *(blocked on Wave 2 completion)*

- [x] 60-03-PLAN.md — `MCPClient` carries zeroized secrets; rmcp error text redacted (exact, then pattern) before it is bounded to 512 characters (D-07) (wave 3)

**Wave 4** *(blocked on Wave 3 completion)*

- [x] 60-04-PLAN.md — MIGRATION section 12 and CHANGELOG entries, the 3.12.0 floor wording, stale-comment sweep and the phase gate (wave 4)

**Scope notes**:

- First among the dependency migrations because it is the only live exposure and it is MSRV-neutral. The research compile trial found three real edits (rename `ClientInfo` to `ClientConfig`, since the deprecated alias fails `clippy -D warnings`; `MCPClient::server_capabilities()` returning `Option<Arc<ServerPeerInfo>>`; the test fixture's `call_tool` returning `CallToolResponse`); that list may be incomplete for tests and examples.
- The 16 MiB and 64 KiB caps live only in `rmcp`'s own client, so a custom Streamable HTTP client or the `auth` feature would re-open RUSTSEC-2026-0462 and -0457; SEC-08 is a standing prohibition, not a one-time fix. Same-origin redirect following in 3.6.0 is known from changelog lines only, which is why SEC-09 demands a test rather than trusting the claim.
- `MCPClient` is `#[doc(hidden)]` and outside the API-surface snapshot, so the `server_capabilities()` change needs a manual `MIGRATION.md` row written here; Phase 64 (SEC-19) verifies every dependency-major row exists.
- Standard compile-fix pattern plus one redirect test; no separate research step.

### Phase 61: Durable-Runtime Correctness

**Goal**: A run's outcome and spend are settled exactly once even when a write fails part-way or an admission is dropped, and the durable-runtime tests that guard this stop flaking.
**Depends on**: Phase 59 (FIXES-04's deliberate break needs the §12.2 register, and any port change is judged against the re-pinned baseline). May run in parallel with Phases 60 and 62; it must land before Phase 63.
**Requirements**: FIXES-04, FIXES-07, FIXES-08, FIXES-09, FIXES-10, FIXES-11, FIXES-12
**Success Criteria** (what must be TRUE):

  1. A run whose outcome write fails after its terminal status write keeps its outcome after redelivery, and fault injection at every write in the sequence shows at most one execution and one Treasurer settlement.
  2. Dropping an in-flight admission cannot refund a run that then commits, shown by a test that drops the admission at each await point, and the fence-marker TTL cap is either changed so a stale writer cannot overwrite a long-lived node-cache entry or recorded as accepted in an ADR-0058 note.
  3. `local_cancel_signals_token`, `cross_instance_cancel_probe` and `treasury_spend_prints_one_row_per_currency` each pass 20 consecutive full-binary runs.
  4. An unquoted Treasurer price with 19 significant digits loads without losing digits, or is refused at load.
  5. `paladin-eval`'s `RunStatusValue` has a `Cancelled` value, an eval scenario can assert `run_status: cancelled`, and the deliberate break has its MIGRATION 12.2 row and allowlist entry.

**Plans**: 9 plans

Plans:
**Wave 1**

- [x] 61-01-PLAN.md — Tracer: required `RunRepositoryPort::transition_with_outcome`, contract clauses first, atomic in-memory/SQLite/Postgres adapters, every implementor forwarding, the 12.2 break registered in the same commit (FIXES-07) (wave 1)
- [x] 61-02-PLAN.md — Lossless-or-refuse money deserializer on all seven Treasurer money fields; a 19-digit unquoted price refused at load (FIXES-12) (wave 1)
- [x] 61-03-PLAN.md — Cancel tests gated instead of racing; treasury spend tests over an explicit window after the last settlement (FIXES-10, FIXES-11) (wave 1)

**Wave 2** *(blocked on Wave 1 completion)*

- [x] 61-04-PLAN.md — Every worker terminal transition on the atomic write; CR-01 regression and the two-mode fault harness on agent completion (FIXES-07) (wave 2)
- [x] 61-05-PLAN.md — Persist, enqueue and settle a submission in a detached task; drop-at-every-poll proof for submit and fork (FIXES-08) (wave 2)
- [x] 61-06-PLAN.md — `RunStatusValue::Cancelled` with schema golden, 12.2 row, allowlist entry and crate-wide allow in one commit (FIXES-04) (wave 2)

**Wave 3** *(blocked on Wave 2 completion)*

- [x] 61-07-PLAN.md — Fault matrix over every remaining graph and agent terminal route, both fault modes (FIXES-07) (wave 3)

**Wave 4** *(blocked on Wave 3 completion)*

- [x] 61-09-PLAN.md — Gap closure: fix the two defects the 61-07 fault matrix found (a failed park write failing a parked run; a failed pending-answers clear failing a completed run), both cells back under the general D-18 invariants, WINDOWS 109 and 110 closed (FIXES-07) (wave 4)

**Wave 5** *(blocked on Wave 4 completion)*

- [x] 61-08-PLAN.md — ADR-0058 fence-cap note (FIXES-09), MIGRATION 12.1/12.5/12.8 and the root, paladin-ports and paladin-storage CHANGELOGs, then the 20-run bar, the cancel stress variant and the phase gate on the final tree (wave 5)

**Scope notes**:

- **Discuss-phase flag (FIXES-07 mechanism): not decided here.** The research disagreed: reorder the two writes so the outcome is recorded before the terminal status, or add an atomic status-plus-outcome operation on `RunRepositoryPort`. The success criterion is mechanism-neutral on purpose: whichever is chosen must pass fault injection at every write, including the case where the later write fails and the run is redelivered, and must show at most one execution and one settlement. A port addition would also carry a contract-suite clause and a §12.2 row; a pure reorder would not. Either way the fix lands before Phase 63.
- Money is the reason for the bar: a re-executed run is a second LLM spend and a second Treasurer settlement.
- FIXES-04 adds a variant to `RunStatusValue`, which is not `#[non_exhaustive]`; it is a deliberate break (re-homed from v0.11.1 Phase 55 D-05) and ships with its row.
- FIXES-10 and FIXES-11 close with the flake fixed, not retried or ignored; the 20-run bar is wall-clock heavy, so plan it as its own verification step.

### Phase 62: Base-Layer Retirement

**Goal**: The unfinished content / general-data base layer is retired under Option C: the dead `Field` and `element` surface and the fenced content repositories are gone, what stays is named, and the entity-sense names are cleaned up, all before `sqlx` touches the repositories that carried them.
**Depends on**: Phase 59 (each removal is a deliberate break needing a §12.2 row and a mirrored allowlist entry). May run in parallel with Phases 60 and 61; it must land before Phase 63.
**Requirements**: ENTITY-06, ENTITY-07, ENTITY-08
**Success Criteria** (what must be TRUE):

  1. A written confirmation, committed before anything is removed, names `Battlefield`'s `FieldName` / `FieldSpec` as the replacement for the base-layer `Field` and `element`.
  2. `Field` and `element` are removed, `CollectionType` / `Item` and the two versioning services remain, the fenced `ContentListRepository` impls and `ingest_content` are deleted in the same break, `cargo check --workspace --all-features --all-targets` is green, and every removal has a `MIGRATION.md` 12.2 row and a mirrored allowlist entry that the allowlist gate reconciles.
  3. The entity-sense identifiers on what remains (`node_id` fields, `get_node_field_versions`) are renamed, and a repository-scan guard rule fails when a retired name returns, shown red on a planted reintroduction.

**Plans**: 8 plans

Plans:
**Wave 1**

- [x] 62-01-PLAN.md — Tracer: ADR-0067 (Option C, `FieldName` / `FieldSpec` as successor concept, Phase-62-only X-03 supersession), PROMOTION row, ADR-0060 (g) pointer; Rust-free commit before any removal (ENTITY-06) (wave 1)

**Wave 2** *(blocked on Wave 1 completion)*

- [x] 62-02-PLAN.md — Retire `Field` and `element` from `paladin-ai-core`, `FieldVersionService` on plain parameters with a restore test, kept items relabelled "kept under Option C" (ENTITY-07) (wave 2)
- [x] 62-04-PLAN.md — Delete `ingest_content` (port + `FileContentFetcher`) and the `ContentListRepository` trait with both storage impls and refusals; schema and `from_pool` untouched (ENTITY-07) (wave 2)

**Wave 3** *(blocked on Wave 2 completion)*

- [x] 62-03-PLAN.md — Pre-rename `FieldVersion` fixture first, then `node_id` → `entity_id` with a `node_id` read-alias and `get_entity_field_versions`; compat tests (ENTITY-08) (wave 3)

**Wave 4** *(blocked on Wave 3 completion)*

- [x] 62-05-PLAN.md — Docs pages and five CHANGELOGs for the Phase 62 breaks (ENTITY-07, ENTITY-08) (wave 4)
- [x] 62-06-PLAN.md — Semver lints measured on the final tree, then MIGRATION 12.2 rows, allowlist entries and crate-wide allows in one commit; legitimacy checkpoint before the tool install (ENTITY-07, ENTITY-08) (wave 4, checkpoint)

**Wave 5** *(blocked on Wave 4 completion)*

- [x] 62-07-PLAN.md — Guard rules 6-8 in `tests/entity_rename_guard.rs` (retired names, base-scoped `node_id` / `nid`, retired files absent), each red before green; carve-out flipped (ENTITY-08) (wave 5)

**Wave 6** *(blocked on Wave 5 completion)*

- [x] 62-08-PLAN.md — Closeout: phase gates on the final tree, D-05 / register-last / fixture-first provenance, ADR-0067 Code Conformance, 62-VALIDATION Wave 0 / Nyquist flags (ENTITY-06, ENTITY-07, ENTITY-08) (wave 6)

**Scope notes**:

- Option C of `55-BASE-LAYER-REVIEW.md` was chosen by the owner at scoping; finishing the content system (Option A) is a feature milestone and out of scope. The removals span four crates.
- **Discuss-phase flag (ENTITY-08):** "node" means only a WarGraph / Campaign vertex (ADR-0060), so the rename must separate entity-sense `node_id` from graph-sense identifiers that stay. A rename that reaches a persisted key needs a serde alias or a migration, as Phase 48's `paladin.node` → `paladin.data` change did.
- The removal lands before the `sqlx` move because `from_pool` lives in the content repositories this phase trims; what remains is what Phase 63 migrates.

### Phase 63: sqlx 0.9 & MSRV 1.94

**Goal**: The workspace builds, ships and documents on Rust 1.94 and `sqlx` 0.9 as one step, the locked SQLite library is out of the advisory range with a floor that stops it regressing, and every SQLite database an earlier release created still opens.
**Depends on**: Phase 60, Phase 61 and Phase 62 (the first migration, the runtime fixes and the base-layer removals all land before the repositories move to `sqlx` 0.9), and through Phase 59 the MSRV version-string gate
**Requirements**: SEC-10, SEC-11, SEC-12
**Success Criteria** (what must be TRUE):

  1. The workspace MSRV reads 1.94 in the manifest, the `msrv` CI job, all three Dockerfiles, the devcontainers and every docs literal, the version-string check fails if any one is reverted, the Docker images build, and `MIGRATION.md` tells a consumer on 1.88 what changes.
  2. `sqlx` locks at 0.9.x with `runtime-tokio` and `tls-rustls-ring-webpki` and without `mysql-rsa`, `cargo tree -i libsqlite3-sys` shows 0.39.0 or newer with a manifest floor whose removal turns a check red, and the RUSTSEC-2026-0459 row (and the `rsa` row if it leaves the lockfile) is deleted from the three mirrored files with `make security` passing.
  3. A SQLite database created by Paladin on `sqlx` 0.8.6 opens and migrates cleanly under 0.9 for every migrator, proven by a test that starts from a 0.8-era database.

**Plans**: 6 plans

Plans:
**Wave 1** *(on the sqlx 0.8.6 tree, before the lock moves)*

- [x] 63-01-PLAN.md — Tracer: genuine sqlx 0.8.6 Garrison/Vault fixture with provenance and constructor-level upgrade tests; D-02 concurrent-writer contract (WAL and shared-cache memory); `.gitattributes`, sidecar ignores, memory package exclude (SEC-11, SEC-12) (wave 1)
- [x] 63-02-PLAN.md — Genuine sqlx 0.8.6 storage fixtures (shared migrator, inline-DDL stores) opened through all ten SQLite constructors, 009-gap and fresh-file cases, storage package exclude (SEC-12) (wave 1)

**Wave 2** *(blocked on Wave 1 completion)*

- [x] 63-03-PLAN.md — Tracer: one atomic commit (D-13) moving MSRV literals to 1.94, sqlx to 0.9 (`sqlite-bundled` + `sqlite-unlock-notify`), `libsqlite3-sys` floor and ban, five Rust edits, both register rows retired, harness re-pointed; 0.8.6 fixtures proven under 0.9 (SEC-10, SEC-11, SEC-12) (wave 2)

**Wave 3** *(blocked on Wave 2 completion)*

- [x] 63-04-PLAN.md — MIGRATION.md section 12 (M-B-60 MySQL TLS, `from_pool` rows, MSRV/sqlx/floor bullets, 0.8 database compatibility), CHANGELOGs, storage README and docs coherence, ADR-0064 D-19 note, devcontainer `sqlx-cli` 0.9.1 pins (SEC-10, SEC-11, SEC-12) (wave 3)
- [x] 63-05-PLAN.md — Recorded scratch-tree negative runs: floor/ban (D-05, D-16), GATE-09 reverted literal and floor boundary, edited migration, unlock-notify removal, busy timeout (SEC-10, SEC-11, SEC-12) (wave 3)

**Wave 4** *(blocked on Wave 3 completion)*

- [x] 63-06-PLAN.md — Docker builds of all three Dockerfiles, live Postgres contract suites and the mysql:8.0 TLS matrix, with a blocking human-verify checkpoint for what this environment cannot run (SEC-10, SEC-11) (wave 4)

**Scope notes**:

- The `sqlx` bump is an MSRV bump: `sqlx` 0.9.1 declares `rust-version = 1.94.0` and cannot compile at 1.88, which is why SEC-10 and SEC-11 are one step. Three Dockerfiles use `rust:1.93` and `cargo install --locked sqlx-cli` fails there; about 25 docs name 1.88.
- Bumping `sqlx` alone leaves `libsqlite3-sys` at 0.30.1 and RUSTSEC-2026-0459 open; the lock needs `cargo update -p libsqlite3-sys` and a direct floor in `paladin-storage` and `paladin-memory`. The floor mechanism and the `cargo-deny` syntax for a version-ranged ban are unverified, so prove the check red.
- The research trial found the code edits small (three `QueryBuilder<'_, X>` lifetime edits, two test `.sql().as_str()` edits; every query call site is a literal, so `SqlSafeStr` is a no-op) and the feature rename (`runtime-tokio-rustls` no longer exists). Its `rustix`, `event-listener` and `serial_test` lockfile bumps belong to Phase 64.
- **Discuss-phase flags:** (a) `sqlite` versus explicit `sqlite-bundled` (the research disagreed; `sqlite-bundled` is the lower-surface default, decide after a concurrent-writer contract run, since "0.8 had unlock-notify always on" is unverified); (b) `mysql-rsa` stays off, retiring RUSTSEC-2023-0071, which assumes the MySQL deployment uses TLS and that `caching_sha2_password` works without it, both to confirm; (c) in-place 0.8 → 0.9 upgrade behaviour (checksums, the #4367 filename rule, the `no_tx` marker) is a research flag, not a known quantity.
- `from_pool(SqlitePool)` is a public signature carrying a dependency major, invisible to every gate, so it needs a manual `MIGRATION.md` row here; Phase 64 (SEC-19) verifies completeness.

### Phase 64: utoipa Trio & Advisory Register Close-Out

**Goal**: The last dependency majors land and the advisory register closes: the OpenAPI stack is on `utoipa` 6 with its measured spec diff reviewed, `zip` leaves the exception list, `chrono` and `chrono-tz` have recorded dispositions, and `make security` passes with none of the interim exceptions.
**Depends on**: Phase 63 (`utoipa` follows `sqlx` and the MSRV raise, and the register can only close on the settled lockfile)
**Requirements**: SEC-13, SEC-14, SEC-15, SEC-16, SEC-17, SEC-19, SEC-20
**UI hint**: no
**Success Criteria** (what must be TRUE):

  1. `utoipa` 6, `utoipa-axum` 0.3 and `utoipa-swagger-ui` 10 land in one change, the `openapi.json` diff is measured, classified hunk by hunk and committed reviewed, and the frozen v0.9 golden is untouched.
  2. The locked `zip` is 9.0.5 or newer and all six `zip` exception rows are deleted from the three mirrored files.
  3. `chrono` is carried under a governed unmaintained-crate exception with an owner, a review trigger and a compensating control, mirrored in `deny.toml`, and `chrono-tz` is either replaced in `crates/paladin-storage/src/cron.rs` with schedule behaviour unchanged under the existing cron tests or, if the timeboxed `croner` 5 + `jiff` spike does not compile cleanly, carried under a governed exception with a stale-tzdata note.
  4. The unsound-crate warnings (`event-listener`, `rustix`, `scc`) are cleared by lockfile bumps or governed, and each of OSV-Scanner alerts 23-25 has a fix or a governing exception.
  5. `make security` and `scripts/check-advisory-register.sh` pass with none of the seven interim exceptions added 2026-11-20 remaining, and every dependency major that appears in a public signature (`from_pool` pools, `OpenApiRouter`, `utoipa::openapi::OpenApi`, the `rmcp` types on `MCPClient`) has a manual `MIGRATION.md` row.

**Plans**: 7 plans

Plans:
**Wave 1** *(disjoint files; no croner, chrono-tz or jiff move yet)*

- [x] 64-01-PLAN.md — Tracer: D-07 DST, gap and timezone-name pin tests on croner 2.2 + chrono-tz (`dst_pin_*` / `pin_*`), and the dated D-08 amendment of ADR-0065 decision 4 (SEC-16) (wave 1)
- [x] 64-02-PLAN.md — Tracer: measure and classify the utoipa 6 `openapi.json` diff (D-01, D-03, D-04, D-06), blocking D-02 owner stop on any wire-visible hunk, then one D-05 commit: trio + `zip` 9.x + regenerated spec + six `zip` rows deleted + `paste` provenance corrected (D-19) (SEC-13, SEC-14) (wave 1)
- [x] 64-03-PLAN.md — Tracer: map OSV alerts 23-25 to crates offline (D-14), with a human-action checkpoint if alert 23 cannot be mapped here (SEC-17) (wave 1)

**Wave 2** *(blocked on Wave 1 completion)*

- [x] 64-04-PLAN.md — Tracer: clear the `event-listener`, `rustix`, `scc` unsound warnings by lockfile bump (D-12), then the unsound gate in `.cargo/audit.toml` and `deny.toml` proven red before green (D-13), then fix or govern OSV alert 23 (D-16) (SEC-17) (wave 2)

**Wave 3** *(blocked on Wave 2 completion)*

- [x] 64-05-PLAN.md — Tracer: D-09 gate re-check, then the one-plan `croner` 5 + `jiff` spike or the D-11 governed `chrono-tz` fallback with a stale-tzdata note; D-08 owner checkpoint on any DST difference (SEC-16) (wave 3)

**Wave 4** *(blocked on Wave 3 completion; settled lock)*

- [x] 64-06-PLAN.md — Tracer: SEC-19 `MIGRATION.md` 12.2 rows for `OpenApiRouter` and `utoipa::openapi::OpenApi`, 12.3/12.8 and CHANGELOG entries, and the D-17 completeness table with a multi-line sweep (SEC-19) (wave 4)

**Wave 5** *(blocked on Wave 4 completion)*

- [x] 64-07-PLAN.md — Tracer: D-18 per-row table of the seven interim exceptions, SEC-15 evidence, SEC-20 gates on the final tree (idempotency, no red intermediate commit), D-15 owner OSV alert checklist (SEC-15, SEC-17, SEC-20) (wave 5)

**Scope notes**:

- The research trial moved the three `utoipa` crates with zero Rust source edits and a 72-line `openapi.json` drift (`{"type":"null"}` moves last in nullable `oneOf`). That is a prediction; the measured diff in this tree is the evidence, and the todo omitted `utoipa-axum` and `utoipa-swagger-ui`, which must move with it. `zip` must lock at 9.0.5 or newer for the six rows to go.
- `chrono` stays on 0.4.x under a governed exception (RUSTSEC-2026-0543, no patch exists); replacing it is out of scope (168 public fields and persisted rows, and twelve third-party crates pull it in regardless). Replacing `chrono-tz` alone would retire -0555 but not -0543.
- **Discuss-phase flag (SEC-16):** the `croner` 5 + `jiff` replacement was not compile-tested (MEDIUM-LOW; `croner` 5.0.0 was eleven days old), `croner` is generic over chrono `TimeZone`, and the `TimeSearchLimitExceeded` mapping is unverified. A spike that falls back to the governed exception is a valid outcome, not a failure.
- Two register side-effects disagree between research files: whether `paste` (RUSTSEC-2024-0436) goes stale on this change, or returns with `tokenizers` in Phase 68 (`deny.toml` uses `all-features = true`), and whether `event-listener` leaves with `sqlx` 0.8 (the trial says it stays at 5.4.1). Re-measure both; trust the trial over the changelog reading.
- SEC-19 is a completeness check across three phases: the `rmcp` row is written in Phase 60, the `from_pool` row in Phase 63 and the `utoipa` rows here, so the requirement closes here.

### Phase 65: z.ai Full Provider

**Goal**: z.ai is a full provider: configured through `llm.zai` like the others, swappable by configuration, honest about its finish reasons and quota errors, documented, and seeded from a real probe.
**Depends on**: Phase 59 (the `LlmConfig.zai` break needs the §12.2 register and the re-pinned semver baseline). Runs in parallel with the dependency chain (Phases 60-64).
**Requirements**: ZAI-01, ZAI-02, ZAI-03, ZAI-04, ZAI-05, ZAI-06
**Success Criteria** (what must be TRUE):

  1. An operator configures z.ai through an `llm.zai` YAML block with a `${ZAI_API_KEY}` placeholder and an environment fallback, and the deliberate `LlmConfig.zai` break is registered in `MIGRATION.md` 12.2 for both `paladin-llm` (row and allowlist entry) and the facade (a manual `N` row with no allowlist entry: the facade's own semver run reports no lint, owner decision 2026-12-09 in plan 65-04).
  2. z.ai appears in `tests/provider_swap_matrix.rs` and the `config_example_roundtrip` fixtures, and the three `provider_factory` tests pass under `--no-default-features --features zai`.
  3. A z.ai `sensitive` finish maps to a content-filter result, `model_context_window_exceeded` maps to something other than `Length`, and a z.ai 429 for a balance or plan limit is distinguished from a transient rate limit so Cadence does not pace on a quota failure, each shown against a scripted vendor body.
  4. Docs, rustdoc, `config.example.yml` and the switching-providers and reasoning-effort tables describe z.ai as a full provider, and the test that pins the `llm.zai` block as unread is removed.
  5. Operator-gated: a dated live probe with a real `ZAI_API_KEY` is recorded (stop-sequence cap, quota-body shapes, the right default model) and the z.ai model table and effort profile are seeded from it (ADR-0061); until it is recorded the z.ai models stay unprofiled and explicit effort is refused rather than guessed.

**Plans**: 12 plans

Plans:
**Wave 1** *(disjoint files)*

- [x] 65-01-PLAN.md — Tracer: `llm.zai` YAML block to the mock wire, `LlmConfig.zai` measured and registered for `paladin-llm` in the same commit; the three z.ai-only `provider_factory` vacuity guards (ZAI-01, ZAI-02, ZAI-06) (wave 1)
- [x] 65-02-PLAN.md — Tracer: z.ai `sensitive` finish to `ContentFilter`, `model_context_window_exceeded` and `network_error` to named errors in the shared engine, buffered and stream (ZAI-03) (wave 1)
- [x] 65-03-PLAN.md — Tracer: harness stop probes at 1, 2, 4, 5 with an honoured check, both z.ai error shapes, and the 65-SEED-PROBE.md template (ZAI-05 pre-gate) (wave 1)

**Wave 2** *(blocked on Wave 1 completion)*

- [x] 65-04-PLAN.md — Tracer: measure the facade `paladin-ai` semver result (A1), owner `checkpoint:decision` on the facade register row (ZAI-01) (wave 2)
- [x] 65-05-PLAN.md — Tracer: z.ai balance/plan 429 to `UsageLimitExceeded` via `error_override` (no Cadence gate, no fallback hop), rate and unknown codes stay paced (ZAI-04) (wave 2)
- [x] 65-06-PLAN.md — Tracer: shipped `llm.zai` example block builds a z.ai agent; roundtrip fixtures; ten-provider swap matrix (ZAI-02, ZAI-06) (wave 2)

**Wave 3** *(blocked on Wave 2 completion)*

- [x] 65-07-PLAN.md — Tracer: z.ai rows on the switching-providers and reasoning-effort tables, ten-provider drift tests, pre-probe (ZAI-06) (wave 3)
- [x] 65-08-PLAN.md — Tracer: configuration guide `### Z.ai`; MIGRATION 12.1/12.5/12.8 rows and both CHANGELOGs; README, appendix, feature-flag page and ADR-0045 amendment; pre-gate `make security` (ZAI-01, ZAI-03, ZAI-04, ZAI-06) (wave 3)

**Wave 4** *(operator gate; blocked on Wave 3 completion)*

- [x] 65-09-PLAN.md — Tracer: offline probe plan and call counts, owner `checkpoint:decision` on bounds, `checkpoint:human-action` live probe with `ZAI_API_KEY` (ZAI-05) (wave 4)

**Wave 5-7** *(evidence-gated tail; each blocked on the previous)*

- [x] 65-10-PLAN.md — Tracer: scrub and curate the transcript, seed `seeded::ZAI` rows from it with the widened probe-date pin, owner `checkpoint:decision` on default model, stop cap, effort wire, quota list (ZAI-05, ZAI-04) (wave 5)
- [x] 65-11-PLAN.md — Tracer: apply the owner's rulings in the adapter and tests; propagate the default model if it changed (ZAI-05, ZAI-04, ZAI-06) (wave 6)
- [x] 65-12-PLAN.md — Tracer: post-probe MIGRATION, CHANGELOG and status prose; every local phase gate on the final tree (ZAI-05, ZAI-06) (wave 7)

**Scope notes**:

- **Human gate (ZAI-05):** needs the owner's `ZAI_API_KEY`. Everything in criteria 1-4 builds against scripted vendor bodies without it; the probe and the seeded rows are a separate, evidence-gated tail plan, never seeded from vendor documentation. The 429 balance-versus-rate split is an inference from documentation until the probe captures real bodies, so criterion 3's mapping is re-verified then; the stop-sequence cap (4 versus 1) also needs the probe.
- The adapter already exists (`paladin_llm::zai`, feature `zai` / facade `llm-zai`, configured by environment variable; quick task 261117-t5c deferred the `llm.zai` block to this milestone). The docs list `glm-5.4` while the adapter pins `glm-5.3`; the probe settles the default.
- Z.ai goes before the Responses wire because it carries the `LlmConfig` break. Making `LlmConfig` `#[non_exhaustive]` so this is the last such break was raised in research and is not taken here (it breaks `..LlmConfig::default()` callers); one registered break is accepted. The Coding Plan recipe (ZAI-07) is v2.

### Phase 66: OpenAI Responses Wire

**Goal**: A developer can call an OpenAI pro-tier model through the existing OpenAI adapter, with `generate` and `generate_stream`, over the Responses wire, charged exactly once and never silently retried, while every existing chat model's requests stay byte-identical.
**Depends on**: Phase 65 (z.ai lands first and carries the `LlmConfig` break), and through it Phase 59
**Requirements**: PROV-05, RESP-01, RESP-02, RESP-03, RESP-04, RESP-05, RESP-06, RESP-07, RESP-08, RESP-09, RESP-10
**Success Criteria** (what must be TRUE):

  1. A developer calls a pro-tier model through `OpenAIAdapter` and gets a response from both `generate` and `generate_stream` over the Responses wire, and a stream that ends without a terminal event is an error rather than a truncated success.
  2. The wire is chosen per model by an operator override and a built-in list of Responses-only ids, a golden request test shows every existing chat model's request unchanged byte for byte, requests send `store:false` by default and never use `previous_response_id`, and calling a Responses-only model on the chat wire returns a typed error that names the fix.
  3. The Treasurer charges a pro call exactly once: usage settles once on `completed`, `incomplete` and `failed` without double-counting reasoning tokens, a pro-tier call has its own longer per-model timeout, and a timed-out pro call is never retried automatically.
  4. A developer can send vision inputs and a structured `response_format` over the Responses wire and opt in to reasoning summaries, and the switching-providers and reasoning-effort docs cover the wire, its `store` default and its timeout behaviour.
  5. Operator-gated: a dated live probe under a spend ceiling is recorded first, and the pro-tier model rows and price rows are seeded from it (ADR-0061); until then the pro ids fail closed on pricing.

**Plans**: 23 plans (16 executed, 7 gap closure)

Plans:
**Wave 1** *(disjoint files)*

- [x] 66-01-PLAN.md — Tracer: offline probe plan: `live_vendor_smoke --responses` (dry-run counts, `--max-calls` ceiling, stream recorder, items P-01 to P-19) and the 66-SEED-PROBE.md template (RESP-09) (wave 1)
- [x] 66-02-PLAN.md — Tracer: golden pin of every seeded OpenAI chat request, then the no-behaviour extraction into `openai/http.rs` (RESP-01) (wave 1)
- [x] 66-03-PLAN.md — Tracer: `LlmError::PostSendFailure` (Permanent, bill-carrying) through the fallback chain, Aegis retry and labels (RESP-04, RESP-05) (wave 1)
- [x] 66-04-PLAN.md — Tracer: `llm.openai.models.<id>.{wire, timeout_seconds, reasoning_summary}` to `OpenAIConfig`, with config-load refusals (RESP-01, RESP-05, RESP-08) (wave 1)

**Wave 2** *(blocked on Wave 1 completion)*

- [x] 66-05-PLAN.md — Tracer: pro-tier `generate` over `/responses`: selector, `store:false`, usage once, never re-sent after send, per-model timeout (PROV-05, RESP-01, RESP-03, RESP-05) (wave 2)

**Wave 3** *(blocked on Wave 2 completion; disjoint files)*

- [x] 66-06-PLAN.md — Tracer: request shaping: flat `text.format`, summary field, 16-token floor, sampling mask, no wire-level tools (RESP-03, RESP-07, RESP-08) (wave 3)
- [x] 66-07-PLAN.md — Tracer: buffered outcomes for completed, incomplete and failed with usage once; summaries in `reasoning`; summary refusal names the setting (RESP-04, RESP-08) (wave 3)
- [x] 66-08-PLAN.md — Tracer: `wire: chat` honoured and the Responses-only 404 named; vision over `/responses` (RESP-06, RESP-07, RESP-03) (wave 3)
- [x] 66-09-PLAN.md — Tracer: prove Treasurer refusal of unpriced pro ids and adapter-direct `cost: None` (RESP-09, RESP-04) (wave 3)

**Wave 4** *(blocked on Wave 3 completion)*

- [x] 66-10-PLAN.md — Tracer: `generate_stream` over `/responses`: one terminal item, every broken stream a post-send failure (RESP-02, RESP-04, RESP-08) (wave 4)

**Wave 5** *(blocked on Wave 4 completion; disjoint files)*

- [x] 66-11-PLAN.md — Tracer: the adapter conformance suite on the Responses wire, and composition tests (RESP-02 to RESP-05, RESP-08) (wave 5)
- [x] 66-12-PLAN.md — Tracer: switching-providers and reasoning-effort docs, example config, MIGRATION and CHANGELOG rows (RESP-10, RESP-09) (wave 5)

**Wave 6** *(operator gate; blocked on Wave 5 completion)*

- [x] 66-13-PLAN.md — Tracer: planned runs and call counts, owner `checkpoint:decision` on candidates and spend ceiling, owner-run live probe with `OPENAI_API_KEY` (RESP-09) (wave 6)

**Wave 7-9** *(evidence-gated tail; each blocked on the previous)*

- [x] 66-14-PLAN.md — Tracer: scrub and curate the transcript, seed the pro rows from it, owner `checkpoint:decision` on timeout, summary levels, prices and the pre-probe readings (RESP-09) (wave 7)
- [x] 66-15-PLAN.md — Tracer: apply the owner's rulings in code (RESP-09, RESP-05, RESP-08) (wave 8)
- [x] 66-16-PLAN.md — Tracer: dated owner-attested price rows, post-probe docs and registers, every phase gate on the final tree (RESP-09, RESP-10) (wave 9)

**Wave 10-15** *(gap closure after `66-VERIFICATION.md`; blocked on Wave 9; 66-18 and 66-19 share wave 11 with disjoint files)*

- [x] 66-17-PLAN.md — Gap closure: deterministic no-re-send tests (WR-04), builder errors reported as not sent (WR-01), SSE reader keeps lines read before an over-long line (WR-05), streamed structured-output and timeout tests (IN-01, IN-02) (RESP-02, RESP-04, RESP-05, RESP-07) (wave 10)
- [x] 66-18-PLAN.md — Gap closure: one price-key rule so a row keyed by the requested id settles a call served under the dated id, on `generate`, `generate_stream` and billed errors (gap 1, CR-02; RESP-04, RESP-10) (wave 11)
- [x] 66-19-PLAN.md — Gap closure: send marker on the attempt spend scope, read by the legacy Aegis patterns, so a timeout that cuts an in-flight Responses-wire call is not retried (gap 2, D-21; RESP-05) (wave 11)
- [x] 66-20-PLAN.md — Gap closure: the same rule in the superstep engine and the `max_loops * 60 s` wall clock, a timer-site audit, and the docs and MIGRATION corrections (gap 2, D-21; RESP-05, RESP-10) (wave 12)
- [x] 66-21-PLAN.md — Gap closure: owner checkpoint on price rows, prices or a fail-closed ruling, then the write-up (gap 3, D-22; RESP-09, RESP-10) (wave 13)
- [x] 66-22-PLAN.md — Gap closure: owner checkpoint on the `VisionError` change, then the typed do-not-re-send signal on the vision surface (WR-06, D-23; RESP-05, RESP-07) (wave 14)
- [x] 66-23-PLAN.md — Gap closure: COVERAGE.md passes the API-coverage seal gate, then every phase gate on the final tree (RESP-04, RESP-09) (wave 15)

**Scope notes**:

- **Human gate (RESP-09):** needs an OpenAI key with pro-tier access and an owner-set spend ceiling. The probe is the first plan; the wire code, config and scripted-vendor tests proceed without it, unprofiled, and the seeded rows are a separate human-gated tail plan. Many Responses details are [M] or [L] confidence in research (streaming payloads for `response.incomplete` and `response.failed`, `incomplete_details.reason` values, usage fields beyond the OpenAPI snapshot, summary availability and organisation verification, idempotency-key honouring, whether `background:true` needs `store:true`, pro-tier efforts and whether pro calls exceed 300 s); none becomes an assumption before the probe runs.
- Shape (research synthesis): a second wire inside `OpenAIAdapter`, not a second adapter, which would add a second `LlmConfig` field (another semver break), a feature flag and factory row, a swap-matrix row and a split Cadence 429 budget. The selector is an operator override on the `#[non_exhaustive]` `ModelOverride` plus a crate-private list of Responses-only ids, so it works for unprofiled pro models and is additive; it is not a new `ModelProfile` field, which would change `paladin-ports`. The first commit extracts the shared HTTP and error plumbing out of the 4443-line `adapter.rs` with no behaviour change.
- Money: a retried pro call is a second invoice, reasoning tokens are already inside `output_tokens`, and an end of stream without a terminal event must not settle as success.
- Deliberately not in this phase: background mode (RESP-11, reconsidered only if the probe shows streaming cannot hold a pro call), wire-level tool calling and its capability flags (RESP-12), `previous_response_id` chaining, hosted tools, name-sniffing wire routing, and routing existing chat models through the Responses wire.

### Phase 67: Model Registry, Pricing & Reasoning Budget

**Goal**: The framework does not spend on a model it cannot recognise, price or budget: retired ids are caught, an unpriced model is reported when a graph is registered, and a reasoning model's token budget can no longer silently produce an empty answer.
**Depends on**: Phase 65 and Phase 66 (the registry and price rows the checks read include the z.ai and pro-tier ids those phases seed or fail closed)
**Requirements**: MODEL-01, MODEL-02, MODEL-03, MODEL-04, MODEL-05, REASON-08, REASON-09, REASON-10
**Success Criteria** (what must be TRUE):

  1. No deprecated `gpt-4` model id remains as a default or fixture in `crates/*/src`, `src/`, `crates/doc-examples` or `tests/`, and the thirteen illustrative `gpt-4` tokens in docs and examples, the pricing-table key included, are replaced or flagged.
  2. A registry-membership check covers the remaining OpenAI model ids and goes red on a retired id, shown on a planted one.
  3. A graph whose node models lack a price row is reported at graph registration, the boot warning enumerates workflow assistants' node models, and the warn-once set is shared between boot and settle time through an additive `pub fn` in `paladin-llm`.
  4. An operator can set a reasoning-budget policy (`ignore`, `warn`, `refuse`, opt-in `raise`) whose default changes no existing request, shown by a golden request test, and an explicit `max_tokens` is never silently raised.
  5. An empty completion caused by reasoning spending the budget reports the effort and `reasoning_tokens` in its error, and the docs explain the OpenAI compiled 4096 default and how to budget for reasoning models.

**Plans**: 19 plans

Plans:
**Wave 1** *(disjoint files)*

- [x] 67-01-PLAN.md — Tracer: per-model reasoning-budget policy and floor on the OpenAI chat wire, the pure judge, metadata keys, the conformance hook (REASON-08) (wave 1)
- [x] 67-02-PLAN.md — Tracer: workflow runs on unpriced node models refused at admission for capped principals; `WarGraph::node_models`, `admit_for_models`; facade baseline refreshed (MODEL-04, MODEL-01) (wave 1)
- [x] 67-04-PLAN.md — Tracer: every shipped default model id to `gpt-4o-mini` with its coupled tests; deployable configs; tokenizer kept (MODEL-01, MODEL-03) (wave 1)
- [x] 67-19-PLAN.md — Tracer: examples/ swept to seeded OpenAI ids, including the four MODEL-02 example sites (MODEL-02, MODEL-03) (wave 1)

**Wave 2** *(blocked on Wave 1; disjoint files)*

- [x] 67-03-PLAN.md — Tracer: registry-membership rule in the model-id gate, planted-id fixtures, docs/src swept including the thirteen tokens; whole copyable set passes (MODEL-03, MODEL-02) (wave 2, after 67-19)
- [x] 67-05-PLAN.md — Provider-level reasoning-budget keys, load-time refusals, the value on all ten adapter configs (REASON-08, MODEL-01) (wave 2)
- [x] 67-06-PLAN.md — Shared warn-once `pub fn`, boot lists workflow node models, rewritten boot line, D-10 seam via `AssistantResolver::workflow_node_models` (MODEL-05, MODEL-04, MODEL-01) (wave 2)
- [x] 67-07-PLAN.md — Retired-id sweep: CLI source, CLI tests and snapshots (MODEL-01, MODEL-03) (wave 2)
- [x] 67-08-PLAN.md — Retired-id sweep: paladin-core, paladin-ports, paladin-herald, paladin-eval (MODEL-01, MODEL-03) (wave 2)
- [x] 67-09-PLAN.md — Retired-id sweep: battalion, storage, memory, web (OpenAPI regen), the D-22 llm tests (MODEL-01, MODEL-03) (wave 2)
- [x] 67-10-PLAN.md — Retired-id sweep: facade services, run engine, config, infrastructure (MODEL-01, MODEL-03) (wave 2)
- [x] 67-11-PLAN.md — Retired-id sweep: facade unit and integration test trees (MODEL-01) (wave 2)

**Wave 3** *(blocked on Wave 2; disjoint files)*

- [x] 67-12-PLAN.md — Reasoning-budget policy on the Responses, DeepSeek, Anthropic and Gemini wires (REASON-08) (wave 3)
- [x] 67-13-PLAN.md — Reasoning-budget policy in the compat engine for all six presets (REASON-08) (wave 3)
- [x] 67-14-PLAN.md — Create/publish of an unpriced workflow assistant refused 422 under the Treasurer; OpenAPI (MODEL-04, MODEL-01) (wave 3)

**Wave 4** *(blocked on Wave 3; disjoint files)*

- [x] 67-15-PLAN.md — Enriched `EmptyCompletion` detail on every adapter; conformance hook made required (REASON-09, REASON-08) (wave 4)
- [x] 67-16-PLAN.md — Workflow node pricing contract in the docs, MIGRATION and CHANGELOG rows, WINDOWS row 67 closed (MODEL-04, MODEL-05, MODEL-01) (wave 4)
- [x] 67-17-PLAN.md — Model-id gate extended to non-test Rust; MODEL-01 end state shown (MODEL-03, MODEL-01) (wave 4)

**Wave 5** *(human checkpoint; blocked on Wave 4)*

- [x] 67-18-PLAN.md — Budgeting docs and example config, human checkpoint on vendor quotes, reasoning registers, folded todos closed, every phase gate (REASON-10, REASON-08, REASON-09, MODEL-03) (wave 5)

**Scope notes**:

- REG and REASON share a theme (what the framework knows about a model before it spends money on it) and the same crate, so they are one phase rather than two thin ones. REASON is the provider-adjacent work the research said to run alongside the provider phases: its plans may be written while Phases 65 and 66 run, and it merges after them because the registry checks need their rows.
- Out by decision: numeric per-model reasoning floors and an effort-to-share advisory (REASON-11, needs captured `finish_reason=length` bodies) and opt-in retry with a larger budget (REASON-12). `raise` is opt-in only, and silently raising a caller's `max_tokens` stays out of scope.
- The MODEL-01 sweep is broad (crates, facade, doc-examples, tests), which is why it sits after the provider phases rather than competing with them. MODEL-05 adds a `pub fn` that the facade-only `make api-surface` will not see; use `scripts/check-semver.sh --package <published name>` as the review evidence (Phase 59).

### Phase 68: Local Embeddings (PR #68)

**Goal**: A developer can embed text offline with the local ONNX embedder behind an off-by-default feature, on the settled dependency graph, with every setup failure typed as permanent and the platform scope stated.
**Depends on**: Phase 64 (the dependency majors settle first so PR #68's lockfile resolves once on the final graph). May run in parallel with Phases 65-67.
**Requirements**: EMBED-01, EMBED-02, EMBED-03, EMBED-04, EMBED-05, EMBED-06, EMBED-07, EMBED-08, EMBED-09, EMBED-10
**Success Criteria** (what must be TRUE):

  1. `LocalEmbeddingAdapter` has been on `main` since merge commit `b5e7eb8` (PR #68, merged 2026-12-03), `Cargo.lock` is consistent with the manifests (`cargo metadata --locked` clean, resolved by cargo rather than hand-merged) and every path dependency carries the workspace version, as recorded in `68-EMBED01-EVIDENCE.md`; and a developer can embed text offline behind the `local-embeddings` feature, which is off by default and not part of `full`.
  2. Each setup failure (missing runtime library, missing model file, size or sha256 mismatch, telemetry guard) returns its own typed error that reads as permanent rather than transient, and the telemetry guard is either kept with a cited source or relaxed where ONNX Runtime has no telemetry.
  3. An operator can place the model files and the ONNX Runtime library by following a documented setup recipe that states the Linux-only platform scope, and the feature passes the `--all-features` clippy and `cargo doc -D warnings` bars with `feature-flags.md`, `installation.md` and the `paladin-llm` feature table listing it.
  4. The embedder reports `token_count` and signals when an input was truncated at 512 tokens, and the claim that a Sanctum snapshot is refused across embedders is verified against the code and the code or the docs corrected to match.
  5. The new dependency set passes `make security` (the `paste` row kept with `tokenizers` provenance and the `fastembed` / `ort` pin comment stating the real reason), and a human-run real-weights embedding run is recorded as evidence with the coverage treatment of code that cannot run in CI stated.

**Plans**: TBD
**Scope notes**:

- **Human gate (EMBED-10):** the real ONNX path never runs in CI, so a person runs it with real weights and the evidence is recorded as `human_needed`; the 82 % coverage floor treatment for the code CI cannot reach is stated, not assumed.
- PR #68 was cut from `70657919` (v0.11.0) and `make api-surface` was never run on it. A trial merge conflicts in exactly three files (`Cargo.lock` and two CHANGELOGs): take `main`'s lock and let cargo add the new packages once.
- Pins (research and owner at scoping): keep `fastembed =7.1.0` and `ort =2.0.0-rc.13` (`ort` 2.0 has no stable release), `sha2` 0.10 and `load-dynamic`, which keeps every HTTP / TLS client out of the tree; the MSRV reason for the exact pins lapses with Phase 63, so the comment states the real one. `local-embeddings` stays out of `full` because `ort` is a release candidate with no security-patch commitment. The `paste` row returns because `deny.toml` uses `all-features = true`.
- **Discuss-phase flags:** (a) typed setup error placement, a new `EmbeddingError` variant versus `LocalEmbeddingError` from the constructor; (b) the telemetry guard is unresolved, since `ORT_DISABLE_TELEMETRY` could not be verified and ONNX Runtime documents telemetry for Windows builds only, so on Linux the guard may be pure friction; (c) the runtime-library pin is Linux-only while the release ships amd64 and arm64, and per-platform pins are v2 (EMBED-11); (d) whether Sanctum / Garrison compares `model_name` is unverified, which is exactly what EMBED-07 settles.
- Unverified in research: a C toolchain in every CI image, `cargo tree --offline` on a cold cache, and licences and advisories for the new packages (checked by name and metadata only).

### Phase 69: Credential & Config Hygiene

**Goal**: No credential or secret reaches a URL, an error message or a pod that should not carry it, and configuration fails closed on a placeholder or an empty override.
**Depends on**: Phase 59 (the key-shape scan and credential probe the hygiene fixes are checked by). Independent of the dependency chain and may run alongside it.
**Requirements**: HYG-01, HYG-02, HYG-03, HYG-04, HYG-05, HYG-06, HYG-07, HYG-08, HYG-09
**Success Criteria** (what must be TRUE):

  1. The News API key is sent in a header, not the URL, and no error text can echo it, and `s3_error_code` sanitises server-controlled text before embedding it.
  2. A `${...}` placeholder left in the Treasurer webhook secret is refused at boot, and an empty `APP_TREASURER_ALLOWANCE_WEBHOOK_SECRET` does not wipe a YAML-configured secret.
  3. Worker pods mount only the configuration they use, with no admin API keys, shown by the rendered manifests, and onboarding does not report "All API keys validated successfully!" after a failed validation.
  4. Tests that mutate the environment cannot race concurrent env readers, the config round-trip test no longer claims an `APP_*` independence it does not have, and `.devcontainer/Dockerfile.dev` pins the same `cargo-release` version the release process uses.
  5. Each feature-stub TODO in `trigger.rs` and `service_runner.rs` is implemented, refused with a typed error, or removed.

**Plans**: 20 plans (17 executed, 3 gap closure; all executed)

Plans:
**Wave 1** *(disjoint files)*

- [x] 69-01-PLAN.md — Tracer: `EnvLookup`/`read_env_from`, additive `apply_env_overrides_from`, `Settings::new_with` and `get_*_config_from`; round-trip test made env-independent (HYG-07, D-09, D-11, D-12) (wave 1)
- [x] 69-02-PLAN.md — Env-mutation gate, allowlist and fixture harness proven red; not wired yet (HYG-07, D-10) (wave 1)
- [x] 69-03-PLAN.md — News API key in an `X-Api-Key` header on a no-redirect client; `s3_error_code` whole-token check; manual credential review recorded (HYG-01, HYG-05) (wave 1)
- [x] 69-04-PLAN.md — `TriggerConditionError` and fail-closed trigger refusals at registration, matching and start; docs corrected (HYG-09, D-13, D-14, D-21) (wave 1)
- [x] 69-05-PLAN.md — Honest onboarding validation summary; devcontainer `cargo-release` 1.1.7; stale council TODO removed (HYG-06, HYG-08, D-16) (wave 1)
- [x] 69-06-PLAN.md — `PALADIN_SERVER_ROLE=worker`: deny-all auth without `http.auth`, allowance still enforced (HYG-04, D-18, D-19) (wave 1)

**Wave 2** *(blocked on Wave 1; disjoint files)*

- [x] 69-07-PLAN.md — Env injection: agent_runtime, trace, engine, node_cache (HYG-07) (wave 2)
- [x] 69-08-PLAN.md — Env injection: run_store, run_queue, run_worker, waypoint, schedules, webhooks, assistants, run_stream, web_server (HYG-07) (wave 2)
- [x] 69-09-PLAN.md — Typed refusal of an explicit notifications opt-in; env injection: notifications, service_runner, file_storage, herald, citadel, queue (HYG-09 D-15/D-20, HYG-07) (wave 2)
- [x] 69-10-PLAN.md — Treasurer webhook secret: `${` refused on the final value, empty env keeps YAML; tests and prose (HYG-02, HYG-03, D-01..D-03) (wave 2)
- [x] 69-11-PLAN.md — Env injection: run_api_wiring (A2 spike, lookup-fed store builders) (HYG-07) (wave 2)
- [x] 69-12-PLAN.md — No production env write; system log, provider factory listing, eval flag, test bootstrap (HYG-07) (wave 2)

**Wave 3** *(blocked on Wave 2; disjoint files)*

- [x] 69-13-PLAN.md — `load_settings_with` replaces `OverlayEnvGuard`; `build_cadence_with_env`; e2e, v0.9 boot and settings tests (HYG-07) (wave 3)
- [x] 69-14-PLAN.md — CLI export `_with_env`; CLI tests scope env to child processes (HYG-07) (wave 3)
- [x] 69-15-PLAN.md — `paladin-worker-secrets`, worker Deployment, worker-secrets gate proven red, every shipped config boots clean (HYG-04, D-04..D-08) (wave 3)

**Wave 4**

- [x] 69-16-PLAN.md — Allowlist finalised, real tree clean; both gates wired into `check-gates` and CI (HYG-07, HYG-04, D-08, D-10) (wave 4)

**Wave 5**

- [x] 69-17-PLAN.md — MIGRATION and CHANGELOG record, API baseline refresh, A3 settled, full phase gate (HYG-01..HYG-09) (wave 5)

**Wave 6-7** *(gap closure after `69-UAT.md`; blocked on Wave 5; 69-19 follows 69-18 because its final gate runs the rustdoc bar 69-18 repairs)*

- [x] 69-18-PLAN.md — Gap closure: rustdoc links that fail the all-features bar, and `shipped_config_boot_test` in the Docker test image's tree shape (G-69-3; HYG-04, HYG-07) (wave 6)
- [x] 69-19-PLAN.md — Gap closure: `Settings::default()` carries `notifications: None`, with MIGRATION, CHANGELOG and the closed owner decision FA-69-09-a (G-69-4; HYG-09) (wave 7)

**Wave 8** *(gap closure after the 2026-12-22 re-verification; blocked on Wave 7: 69-19 also edits `src/config/settings.rs`)*

- [x] 69-20-PLAN.md — Gap closure: `Settings::new()` reads only `APP_*` variables and reports a non-Unicode one by name, never by value (CR-01; HYG-07) (wave 8)

**Scope notes**:

- This is the credential-handling code the project's manual review exists for (no Rust SAST gates a merge): follow `.github/instructions/security.instructions.md` for HYG-01 (a header-borne credential means the client must not follow redirects) and HYG-05 (redact before bound), and record the review in the phase.
- HYG-08 edits `.devcontainer` files that Phase 63 also rewrites for the MSRV literal; if the phases overlap, land HYG-08 after Phase 63.
- HYG-09 is a per-stub decision (implement, typed refusal, or remove), in the same fence-not-finish spirit as v0.11.1 Phase 55.
- This phase, Phases 61, 62, 67 and 70 together split the 33 todos the Phase 58 re-home register addressed to `v0.12.0 Phase 1` by theme, on purpose: research named a single backlog phase as the v0.11.1 failure mode.

### Phase 70: CI Evidence & Documentation Currency

**Goal**: What a contributor or operator reads and runs is true: the coverage upload and the bare-host coverage path are settled and recorded, the testing guide inventories every ignored test, and the docs name only the features, variables and wording the code supports.
**Depends on**: Phase 67, Phase 68 and Phase 69 (the docs describe z.ai, the Responses wire, local embeddings and the final configuration surface, so they are written against the finished code)
**Requirements**: CIREL-11, CIREL-12, DOCS-09, DOCS-10, DOCS-11, DOCS-12, DOCS-13, DOCS-14, DOCS-15
**UI hint**: no
**Success Criteria** (what must be TRUE):

  1. The Codecov upload either authenticates and fails the job on error or is removed, and no longer sweeps non-coverage JSON files, and the bare-host coverage path (`make services-up`, password-protected Redis) has been walked and the result recorded.
  2. The testing guide has an `#[ignore]` inventory, and every copy-paste Cargo snippet in the docs names only features that exist.
  3. The docs name no environment variable that no code reads, the `paladin-cli` rename is complete including the CLI's own messages, and `paladin-cli setup-check` prints its sections in a stable order with no bare headings on a keyless run.
  4. The `EmbeddingPort` literal backslash-n, the split doc comment in `worker.rs` and the stale "latest run" wording are fixed, `CODEQL-DISMISSALS.md` line anchors are current, `.planning/codebase/CONCERNS.md` and `TESTING.md` are refreshed, and the OpenAI 429 header-name evidence rests on a fetched quote or is recorded as attestation-only.

**Plans**: 14 plans

Plans:
**Wave 1** *(disjoint files)*

- [x] 70-01-PLAN.md — CodeQL dismissal register: anchor clause proven red, 45 rows anchored, 19 stale lines refreshed, row 28 re-reviewed; due on `main` before 2027-01-01 by a maintainer merge, together with this branch's source (DOCS-14, D-20, D-21) (wave 1)
- [x] 70-02-PLAN.md — `setup-check` ordered sections and a row per unconfigured variable, snapshot as the docs sample, page rewritten to match the code (DOCS-12, DOCS-11, D-12..D-15, D-23) (wave 1)
- [x] 70-03-PLAN.md — Evidence file opened with the fetched OpenAI quote, retry-header rustdoc, the DOCS-13 doc comments, the bare-host runbook (DOCS-15, DOCS-13, CIREL-12, D-16, D-17, D-24) (wave 1)
- [x] 70-04-PLAN.md — Feature names in docs snippets and tables checked against `cargo metadata`; crate map corrected (DOCS-10, D-07) (wave 1)
- [x] 70-05-PLAN.md — `#[ignore]` inventory in the testing guide with a two-way gate (DOCS-09, D-09) (wave 1)

**Wave 2** *(blocked on Wave 1: 70-02 also edits the CLI test module, CHANGELOG and MIGRATION)*

- [x] 70-06-PLAN.md — `paladin-cli` rename finished in the binary, its messages, examples and docs, with a guard (DOCS-11, D-10, D-22) (wave 2)

**Wave 3** *(blocked on Wave 2: shares the CLI docs pages)*

- [x] 70-07-PLAN.md — Environment-name guard with a reasoned allowlist; unread variables removed from the docs (DOCS-11, D-08) (wave 3)

**Wave 4**

- [x] 70-08-PLAN.md — The three new guards wired into `check-gates` and the required CI job (DOCS-09, DOCS-10, DOCS-11, D-11) (wave 4)

**Wave 5** *(disjoint files; 70-10 waits for the maintainer, 70-09 does not)*

- [x] 70-09-PLAN.md — `CONCERNS.md` and `TESTING.md` re-mapped, full local gate and credential review (DOCS-14, D-19) (wave 5)
- [x] 70-10-PLAN.md — Codecov upload authenticated, single-file, failing on error, skipped on forks; one green run recorded (CIREL-11, D-01..D-06; checkpoint: `CODECOV_TOKEN`) (wave 5)

**Wave 6** *(blocked on Wave 5: shares the testing guide and the evidence file)*

- [x] 70-11-PLAN.md — Bare-host coverage walk recorded and the guide corrected (CIREL-12, D-17, D-18; checkpoint: maintainer's walk) (wave 6)

**Gap closure, wave 1** *(closes the gaps in 70-VERIFICATION.md; disjoint files)*

- [x] 70-12-PLAN.md — Object-store names in the onboarding docs, the generated `.env` and the k8s manifest corrected to `APP_MINIO_*`; queue lines name `APP_REDIS_*`, and `REDIS_URL`/`QDRANT_URL` are labelled as `setup-check` inputs; environment-name guard no longer accepts test literals on operator docs (DOCS-11, D-08) (gap closure, wave 1)
- [x] 70-13-PLAN.md — `lcov.info` untracked, removed before measuring, and uploaded only when the run wrote it, with a harness; guide simplified (CIREL-11) (gap closure, wave 1)

**Gap closure, wave 2** *(blocked on gap-closure wave 1: describes the tree both plans leave)*

- [x] 70-14-PLAN.md — Bare-host walk recorded in `CONCERNS.md`, guard descriptions restated, local gate run (DOCS-14, DOCS-11, D-19) (gap closure, wave 2)

**Scope notes**:

- **Human gates:** CIREL-11 needs the maintainer's decision (a `CODECOV_TOKEN` and `fail_ci_if_error`, or dropping the step), and CIREL-12 needs a bare host with Docker; they are checkpoints, not agent-run steps, and the documentation items do not wait on them.
- The docs are written last on purpose: DOCS-10 and DOCS-11 can only be true once the `zai` and `local-embeddings` features and every new variable exist. DOCS-15 exists because the research could not reach the OpenAI documentation hosts, so a fetched quote needs a session that can.

### Phase 70.1: Pre-release gap closure: onboarding merge, config docs, k8s manifests, bare-host coverage (INSERTED)

**Goal:** Someone who follows the shipped onboarding, configuration and Kubernetes material ends with a setup that works and has lost nothing: the wizard keeps every line of an existing `.env` and reports what really happened, `paladin-cli` uses the `.env` it wrote and honours its global flags, every documented configuration loads, the shipped worker manifest boots, and the bare-host coverage path is settled before the release.
**Requirements**: HYG-10, HYG-11, HYG-12, HYG-13, HYG-14, HYG-15, DOCS-16, DOCS-17, DOCS-18, CIREL-13
**Depends on:** Phase 70
**Success Criteria** (what must be TRUE):

  1. Merging into an existing `.env` keeps every line in place, changes only the keys the operator entered, adds the optional lines the file lacks, and is the preselected answer; an unreadable file stops the wizard; and the closing screen claims a ready environment only when at least one key was validated and none failed.
  2. Every `paladin-cli` build loads `./.env` at start, the process environment wins, no parent directory is searched, `setup-check` says where each key came from, and a malformed line is reported by number without its text.
  3. `--quiet` leaves only the requested result on stdout for every command, with errors and warnings on stderr and unchanged exit codes, and the default output does not change.
  4. Every Paladin and battalion configuration on the documentation pages and in `examples/cli_configs/`, and every one that `battalion new`, `muster` or the wizard writes, loads through the loader `paladin-cli` uses, held by tests in CI; the usage page says which battalion types the CLI runs; and the onboarding page describes only what the wizard does.
  5. The image `Dockerfile.server` builds has every backend the shipped worker manifest selects, that manifest satisfies the boot rules, the Deployment passes settings under names the application reads, worker pods hold no admin key, and no documented command removes a Secret key it does not name.
  6. A bare-host `make coverage` run has a recorded `Lines:` figure, or the cause of `database is locked` is established and the owner's decision on it is recorded.

**Plans:** 14/14 plans complete

Plans:

**Wave 1** *(disjoint files)*

- [x] 70.1-01-PLAN.md — Onboarding Merge edits `.env` line by line and loses nothing; an unreadable file aborts; CLI unit and doc tests run in CI (HYG-10, D-01, D-02, D-03, D-05) (wave 1)
- [x] 70.1-02-PLAN.md — Worker image, worker manifest, Deployment variables and Secret commands corrected, held by a manifest test (HYG-14, HYG-15) (wave 1)
- [x] 70.1-03-PLAN.md — `paladin-cli` loads `./.env` before the runtime starts, and `setup-check` shows key origin (HYG-12, D-06 to D-10) (wave 1)
- [x] 70.1-12-PLAN.md — The loader accepts `inline:` Paladin entries; files from `battalion new`, `muster` and the wizard load; council and grove examples removed (DOCS-18) (wave 1)

**Wave 2** *(blocked on Wave 1: shares `onboarding.rs`, the CLI test registry, the usage page and `Cargo.toml`)*

- [x] 70.1-04-PLAN.md — Merge first and preselected, a truthful closing screen, and an onboarding page that matches the wizard (HYG-10, HYG-11, DOCS-17, D-04, D-05) (wave 2)
- [x] 70.1-05-PLAN.md — Every documented and shipped Paladin configuration loads, held by a test (DOCS-16) (wave 2)
- [x] 70.1-11-PLAN.md — `dotenv` replaced by `dotenvy` in the last callers, RUSTSEC-2021-0141 retired, the `.env` todo closed (HYG-12, D-06) (wave 2)

**Wave 3** *(blocked on Wave 2: shares the command files and the documentation guard; the two plans have disjoint files)*

- [x] 70.1-06-PLAN.md — One output mode set once; quiet `setup-check`, `features`, `council`, `muster` and `onboarding` (HYG-13) (wave 3)
- [x] 70.1-13-PLAN.md — Every shipped battalion example loads, held by the same test, and its comments match the command (DOCS-18) (wave 3)

**Wave 4** *(blocked on Wave 3; disjoint files; 70.1-08 waits for the owner, 70.1-14 does not)*

- [x] 70.1-08-PLAN.md — Owner's ruling on how far `./.env` is trusted, carried out and tested (HYG-12; checkpoint: owner decision) (wave 4)
- [x] 70.1-14-PLAN.md — Every documented battalion configuration loads, held by the same test; the usage page says what `battalion run` does with each type (DOCS-18) (wave 4)

**Wave 5** *(blocked on 70.1-14: shares the usage page; does not need 70.1-08)*

- [x] 70.1-07-PLAN.md — Quiet `agent`, `maneuver`, `battalion`, `arsenal` and exports; the contract documented once (HYG-13) (wave 5)

**Wave 6** *(blocked on every code plan)*

- [x] 70.1-09-PLAN.md — CHANGELOG, MIGRATION and `CONCERNS.md`, full local gate and credential review (HYG-10 to HYG-15, DOCS-16 to DOCS-18, D-10) (wave 6)

**Wave 7** *(measured on the finished tree)*

- [x] 70.1-10-PLAN.md — Bare-host coverage walk with a control run, recorded and the guide corrected (CIREL-13; checkpoint: maintainer's walk) (wave 7)

**Scope notes**:

- **Human gates:** 70.1-08 needs the owner's ruling on the `.env` trust question, and 70.1-10 needs the maintainer's host (Phase 70 D-17). Neither is agent-run.
- HYG-15 also covers worker pods holding admin keys (R-30). Phase 69 (HYG-04) already fixed that; this phase re-checks it and closes the todo.
- **DOCS-18** was added on 2026-12-31 by the owner's decision on battalion configurations. It makes files load and pages truthful and adds no capability: running a Campaign or a Chain of Command from the CLI, configuration files for Council and Grove, a Maneuver run without a terminal, battalion settings that load and are not applied, and an LLM analysis in `muster` become pending todos for Phase 71.

### Phase 71: Crate Release

**Goal**: `v0.12.0` is cut through the repaired pipeline after a rehearsal: every pending item is closed or re-homed with an owner, an rc tag publishes all twelve crates, and the real tag leaves all twelve on crates.io.
**Depends on**: Phase 70 (and through it every earlier phase)
**Requirements**: SHIP-11, SHIP-12, SHIP-13, SHIP-14, SHIP-15
**Success Criteria** (what must be TRUE):

  1. Every pending todo is closed or re-homed with an owner, and the stale `.planning/HANDOFF.json` is removed.
  2. The seven section-11 sign-off boxes and the `v0.10.0` tag box are ticked by the maintainer or noted as superseded.
  3. A `v0.12.0-rc.N` tag publishes all twelve crates before the real tag, with the workspace, the twelve manifests, the changelogs and every user-facing version string in agreement because the version-string gate demands it, and `check-semver` against the `0.11.1` baseline reporting a non-zero check count whose breaks match the registered `MIGRATION.md` 12.2 rows exactly.
  4. `v0.12.0` is on crates.io for all twelve crates through Trusted Publishing, confirmed by registry read-back, with coverage at or above the 82 % floor, and the crate-wide semver allows are retired at the post-tag baseline re-pin.
  5. `MIGRATION.md` section 12 carries a consumer upgrade statement covering every registered 12.2 break and the MSRV raise to 1.94, and the workspace and all twelve crates read `0.12.0`.

**Plans**: TBD
**Scope notes**:

- Suggested ordering, as Phase 58 ran it: lockstep bump (the version-string gate is red until every string moves) → release pull request with the Phase 59 gates on → offline reproduction of any release blocker → rc tag rehearsal → real tag through `release.yml` → registry read-back → post-tag baseline re-pin. The merge, the rc tag, the release tag, the sign-off ticks and the ruleset context rename are maintainer-gated checkpoints.
- An rc published to crates.io is a one-way door for that version string (yank is the only undo), so the plan decides how real the rehearsal is before anything is pushed; SHIP-13 requires all twelve crates publishing.
- SHIP-15 (added at roadmap approval, 2026-12-02) names the lockstep bump to `0.12.0` and the `MIGRATION.md` §12 consumer upgrade statement; criterion 3 verifies the bump and that the registered 12.2 breaks match what `check-semver` finds, and criterion 5 the statement.

## Progress

| Phase | Milestone | Plans Complete | Status | Completed |
|---|---|---|---|---|
| 1-4 | v0.7.1 | 38/38 | ✅ Shipped | 2026-08-04 |
| 5. Milestone 2-3 Ground Truth | v0.8.0 | 13/13 | ✅ Complete | 2026-08-05 |
| 6. Verified Gap Closure | v0.8.0 | 10/10 | ✅ Complete | 2026-08-05 |
| 7. Workspace Ground Truth & Recorded Answers | v0.8.0 | 13/13 | ✅ Complete | 2026-08-06 |
| 8. Verified Defect Closure | v0.8.0 | 9/9 | ✅ Complete | 2026-08-07 |
| 9. Release & Security Gate Integrity | v0.8.0 | 7/7 | ✅ Complete | 2026-08-08 |
| 10. Milestone 7-8 Ground Truth & Recorded Account | v0.8.0 | 11/11 | ✅ Complete | 2026-08-08 |
| 11. Facade Residue & Deferred Register Disposition | v0.8.0 | 5/5 | ✅ Complete | 2026-08-09 |
| 12. Supply-Chain Gate Integrity | v0.8.0 | 4/4 | ✅ Complete | 2026-08-10 |
| 13. Milestone 9-12 Ground Truth & Recorded Account | v0.8.0 | 13/13 | ✅ Complete | 2026-08-10 |
| 14. API Contract Truthfulness | v0.8.0 | 8/8 | ✅ Complete | 2026-08-12 |
| 15. Coverage & CI Quality Gates | v0.8.0 | 10/10 | ✅ Complete | 2026-08-13 |
| 15.1 Git & CI Governance (INSERTED) | v0.8.0 | 10/10 | ✅ Complete | 2026-08-14 |
| 16. Documentation Currency & the Architecture Gap | v0.8.0 | 14/14 | ✅ Complete | 2026-08-24 |
| 17. Additional LLM Provider Adapters | v0.8.0 | 22/22 | ✅ Complete | 2026-08-23 |
| 18-21 | v0.9.0 | 25/25 | ✅ Shipped | 2026-09-01 |
| 22-37.1 | v0.10.0 | 231/231 (228 executed, 3 superseded) | ✅ Shipped | 2026-09-23 |
| 38-51 | v0.11.0 | 174/174 | ✅ Shipped | 2026-10-27 |
| 52-58 | v0.11.1 | 84/84 | ✅ Shipped | 2026-11-06 |
| 59. Owner Decisions & Gate Repair | v0.12.0 | 12/12 | Complete    | 2026-12-03 |
| 60. rmcp 3 Migration | v0.12.0 | 4/4 | Complete    | 2026-12-04 |
| 61. Durable-Runtime Correctness | v0.12.0 | 9/9 | Complete    | 2026-12-07 |
| 62. Base-Layer Retirement | v0.12.0 | 8/8 | Complete    | 2026-12-07 |
| 63. sqlx 0.9 & MSRV 1.94 | v0.12.0 | 6/6 | Complete    | 2026-12-08 |
| 64. utoipa Trio & Advisory Register Close-Out | v0.12.0 | 7/7 | Complete    | 2026-12-09 |
| 65. z.ai Full Provider | v0.12.0 | 12/12 | Complete    | 2026-12-10 |
| 66. OpenAI Responses Wire | v0.12.0 | 23/23 | Complete    | 2026-12-12 |
| 67. Model Registry, Pricing & Reasoning Budget | v0.12.0 | 19/19 | Complete    | 2026-12-14 |
| 68. Local Embeddings (PR #68) | v0.12.0 | 9/9 | Complete    | 2026-12-15 |
| 69. Credential & Config Hygiene | v0.12.0 | 20/20 | Complete    | 2026-12-24 |
| 70. CI Evidence & Documentation Currency | v0.12.0 | 0/TBD | Not started | - |
| 71. Crate Release | v0.12.0 | 0/TBD | Not started | - |

**v0.8.0 shipped 2026-08-24:** 14 phases, 149 plans, 65/65 requirements, 1,014 commits
(`be2ff05..48ac11a5`). Audit status `tech_debt` — no blockers; see
[`milestones/v0.8.0-MILESTONE-AUDIT.md`](milestones/v0.8.0-MILESTONE-AUDIT.md).

**v0.9.0 shipped 2026-09-01:** 4 phases, 25 plans, 20/20 requirements, 240 commits
(`48ac11a5..3957d701`). Audit status `tech_debt` — no blockers; see
[`milestones/v0.9.0-MILESTONE-AUDIT.md`](milestones/v0.9.0-MILESTONE-AUDIT.md). Tag `v0.9.0`
cut post-close (2026-09-01) on merge commit `0b5d4106`: release run `33542459191` fully green,
all eleven crates on crates.io at `0.9.0` — the first stable release since 0.5.1, reconciling
release numbers with milestone names. See MILESTONES.md.

**v0.10.0 shipped 2026-09-23:** 19 phases (22-37.1), 231 plans (228 executed, 3 superseded),
88/89 requirements (SHIP-05 superseded by SHIP-06), 1,678 commits (`495483ef..6a08c293`,
2026-09-01 → 2026-09-23). Audit status `tech_debt` — no blockers; see
[`milestones/v0.10.0-MILESTONE-AUDIT.md`](milestones/v0.10.0-MILESTONE-AUDIT.md). Released as
two tags: `v0.10.0` on merge commit `1d4a9724` (2026-09-18) published 3 of 12 crates before a
publish-order defect stopped the pipeline; `v0.10.1` on merge commit `f7dae267` (2026-09-21,
release run `35659477719`) published all twelve, and the three `0.10.0` orphans were yanked.
Closeout type `override_closeout` (0 unverified phases; 3 superseded Phase 37 plans; 2 open
artifacts acknowledged). See MILESTONES.md.

**v0.11.0 shipped 2026-10-27:** 15 phases (38-51, with 50.1 inserted and 48-51 added mid-milestone),
174 plans, 281 tasks, 63/66 requirements (ADOPT-01…03 superseded at source), 34 days
(2026-09-24 → 2026-10-27; 1,126 commits on the release PR #59 per GitHub, `df24689c` → `70657919` →
`a49200da`). Audit status `tech_debt` — no blockers; see
[`milestones/v0.11.0-MILESTONE-AUDIT.md`](milestones/v0.11.0-MILESTONE-AUDIT.md). Released on one
tag: `v0.11.0` on merge commit `70657919` (2026-10-26, release run `40396108246`) published all
twelve crates at `0.11.0`; `Coverage` 92.74 % on that commit. Closeout type `override_closeout`
(0 unverified phases; 9 open artifacts acknowledged — three root-cause-only debug sessions whose fixes
landed in Phase 50, two tooling false positives, four pending todos). See MILESTONES.md.

**v0.11.1 shipped 2026-11-06 (closed 2026-11-07):** 7 phases (52-58, integer phases only — no
insertion, no extension), 84 plans, 172 tasks, 52/53 requirements (FIXES-04 re-homed to the next
minor by Phase 55 D-05), 11 days from roadmap to tag (2026-10-27 → 2026-11-06; 443 commits on the
release PR #64 per GitHub after PRs #61 and #62, `70657919` → `84686acfb` → `8b23cb4c5` →
`251303bcd` → `6082a787e`). Audit status **`passed`** — the first in this corpus — see
[`milestones/v0.11.1-MILESTONE-AUDIT.md`](milestones/v0.11.1-MILESTONE-AUDIT.md). Released on one
tag: `v0.11.1` on merge commit `251303bcd` (2026-11-06, release run `42304251278`) published all
twelve crates at `0.11.1`; `Coverage` 92.86 % on the release PR head; `WINDOWS.md` `open_count: 0`
at the tag. Closeout type `override_closeout` (0 unverified phases; 45 open artifacts acknowledged —
all pending todos, 41 of them the dated re-home register Phase 58 wrote by design). See MILESTONES.md.

## Not In This Roadmap

Deliberate omissions, so a later reader does not mistake them for oversights.

### Shipped work — the large majority of the corpus

- **Shipped Milestone-1 work.** 98% of the milestone's task items are done. The per-requirement
  record is the *Milestone 1 as-shipped ledger* in `REQUIREMENTS.md`; re-planning it as phases
  would be fiction.

- **Shipped Milestone 2-3 work — which is nearly all of it.** Sanctum and RAG (Epics 11-12),
  Sentinel vision (Epics 13, 20), autonomous planning and handoffs (Epics 14, 21), Conclave
  (Epic 15), Council and Grove (Epic 16), the Maneuver Flow DSL (Epic 17), the CLI consolidation
  and enhancement (Epics 17.5, 18), Herald consolidation (Epic 19), the Paladin registry and
  Commander metadata export (Epic 22), the scheduler port and CLI configuration wiring (Epic 23)
  and the test/benchmark hardening (Epic 24) all have shipped artefacts in the tree. Phase 5
  verifies the record; it does not rebuild the features.

- **Shipped Milestone 4-6 work — which is all of it except five defects.** The Cargo workspace and
  every crate extraction, the feature-flag matrix and CLI feature gate, and all four Milestone 6
  relocations are **verified shipped against the tree**, not merely claimed.

- **Shipped Milestone 7-8 work — which is all of it bar six verified items.** The four crate
  extractions behind the cost-benefit gate, the `Dockerfile.chef` workspace adaptation, the ten
  per-crate Makefile targets, the five-benchmark migration, the whole `v0.1.0-rc.1` release cycle,
  the 25 List A deletions, `src/core/` reduced to exactly six files, the `use_cases` → `services`
  rename, the actix removal and cargo-deny ban, the three mounted axum delivery routes, and the
  reconciliation's fifteen commits (~10,250 net LOC removed).

- **Shipped Milestone 9-12 work — which is all of it bar the record and four defects.** The whole
  Milestone 9 orchestrator subsystem (`execute_workflow()` at
  `src/application/services/orchestration/mod.rs:382`, the `WorkflowRepository` port and its SQLite
  adapter, the content processors, the orchestrator bridge, `AuthPort` and RBAC); the whole
  Milestone 10 tooling set (pre-commit with a CI gate, cargo-audit reading `audit.toml`, cargo-deny,
  OSV-Scanner with SARIF, a CycloneDX SBOM in the release pipeline, `release.toml` with
  tag-triggered publishing, the `verify-tag-source` guard and committed GitHub rulesets); the mdbook
  with `warning-policy = "error"`, mdbook-mermaid, the full chapter hierarchy and all six
  deployment-topology pages; and the whole Milestone 12 web API (agent registry and controller,
  `paladin-server`, SSE streaming, in-process jobs, the unified error envelope, health/ready,
  request logging, CORS/body-limit/timeout layers, tower-governor rate limiting, API-key and bearer
  auth with per-agent roles, OpenAPI with a committed drift baseline, `Dockerfile.server`,
  `docker-compose.yml` and `k8s/`). **37 rows verified directly against the tree.** Phase 13 records
  them; no phase rebuilds them.

### Signals that are not work

- **Open checkbox counts as a backlog.** 542 items are unchecked across 75 task lists. Five runs of
  verification found them wrong in *both* directions — understating shipped reality (Conclave 129
  and Sanctum 111, both shipped), overstating completion (CLI isolation fully checked with three
  dependencies still unconditional), contradicted outright (Milestone 8's three), vacuous
  (Milestone 12's three are feature-branch scaffolding) and nonexistent (project-management's one is
  a formatting example inside a template). **Exactly one block survives: Milestone 11's 26**, and
  DOCS-01 owns it.

- **Milestone 5's, Milestone 6's, Milestone 9's and Milestone 10's checkbox counts** — all
  corroborated or contradicted by code, none converted into tasks.

- **`REQ-master-plan-epics-11-18` as new scope.** It is the origin document for Epics 11-18, dated
  2026-01-29; every one of those epics was ingested in run 2 and most are verified shipped. Its
  value is provenance — the dependency graph and the epic-level risk assessment — not scope.

### Relocations, not gaps

- **`STABLE_API.md`, `docs/FEATURE_FLAGS.md`, `docs/MIGRATION.md`, `docs/CONFIGURATION.md`,
  `docs/PERFORMANCE_BASELINE.md`, `docs/RELEASE_CHECKLIST.md`, `docs/VERSIONING_POLICY.md`,
  `docs/BUILD_BASELINES.md`, `docs/INTEGRATION_TESTS.md`.** Absent from the paths their PRDs name,
  but shipping as mdbook chapters after the Milestone 11 overhaul — which `docs/MIGRATION_LOG.md`
  records. Recording the relocation is ARCH-05 and HARD-01; building them would be duplicate work.

- **Four stale module and document paths in run-5 requirements** — `listener_service.rs`,
  `src/application/ports/output/llm_port.rs`, `docs/Design/Design_and_Architecture.md` and the
  README demos clause. Corrected at source by ORCH-03, not rebuilt.

### Positions that would break things if implemented as written

- **The 14 requirements that shipped code superseded by outcome** (HARD-01) — actix-web as a
  `paladin-web` dependency, the `storage-sqlite` flag, the per-crate ordered publish dry run, the
  `ml` feature gate, the Milestone 8 Epic 3 no-extraction mandate, the 160-file facade target (the
  tree reads 136), and the root-path documentation deliverables.

- **A `paladin-cli` crate, MCP transport feature flags, and `vision` gating the encryption
  crates.** The last would break `cargo build --no-default-features`, because `chacha20poly1305`
  and `zeroize` serve user auth and Citadel encryption, not vision.

- **A migration between the two shipped vision surfaces.** Both ship;
  `intel/code-verification.md` records this as coexistence and says to confirm intent first.

### Explicit non-goals from the source milestones

- **Hot-reloading `config.yml`**, **terminating TLS in `paladin-server`**, **fine-grained scopes
  beyond `allowed_roles` plus the admin gate**, and **encrypting configuration at rest** — all
  Milestone 12 non-goals, recorded so they are not mistaken for omissions.

- **Rewriting the 35 mdbook appendix files** — Milestone 11 Epic 3 non-goal. One exception is under
  decision: `design-and-architecture.md`, whose relocation into that exempt chapter is precisely
  why its gap survived (DOCS-02).

- **Benchmark regression detection (`critcmp`, `github-action-benchmark`)** — Deferred-QA Epic 25
  non-goal. Note the inversion: it already ships as `benchmark-regression-signal` from Milestone 7
  Epic 3, while the `bench-check` compile prerequisite does not (PIPE-01).

- **Building `paladin-arsenal`, `paladin-sanctum` or `paladin-ml`.** None exists. The first two are
  named only by a superseded disposition record that contradicts its own governing PRD (FACADE-04);
  the third is a *placement condition* on reintroducing a removed feature (FACADE-03), not a
  deliverable.

- **A future content-delivery crate.** Reserved by Milestone 7 Epic 1 as the "correct long-term
  home" for `file_content_repository.rs`; the file was then deleted and no later document mentions
  the crate. Carried as a v2 note, not a phase.

### Decisions this roadmap records but does not take

- **Resolving the 30 competing variant groups / 69 warnings.** Recording answers is in scope
  (RECON-02 … RECON-07, VERIFY-03 … VERIFY-06, ARCH-03, ARCH-04, SEC-01, SEC-02, HARD-01 … HARD-07,
  WEB-01, PIPE-02). Picking winners inside `REQUIREMENTS.md` is not — the user has stated that
  variants are expected and that settling past disagreements is not the goal of this ingest. Where
  shipped code settles a variant, that is recorded as a **fact about the tree**, at the top of the
  precedence order, not as a decision taken here. **Group 29 is the one variant shipped code cannot
  settle**: the tree carries the Milestone 12 shape and the Milestone 9 mechanism simultaneously.

- **Promoting the eleven ADR candidates.** **Zero locked decisions exist across all 263 corpus
  documents** — no ADR-typed and no SPEC-typed document exists anywhere. Promotion requires
  re-tagging the source via `--manifest` and re-running ingest; manufacturing a lock inside a
  planning artefact would fabricate authority the corpus does not contain. SEC-01 and SUPPLY-03
  record the recommendation for the two candidates with a live operational cost — the same subject,
  from two different milestones — and do not act on it.

### Tech debt tracked as v2

- **Decomposing the three oversized service files** (2,757 / 2,294 / 1,840 lines) — real debt, no
  ingested requirement demands it. *2026-10-24, Phase 46: waived -- WINDOWS row 80.*

- **Clone/lock-contention work** — the 383 `.clone()` calls and nine orchestrator locks flagged in
  `codebase/CONCERNS.md`. Blocked on Phase 3 producing benchmark evidence first. *2026-10-24, Phase 46: waived -- WINDOWS row 81.*

- **The `paladin-core` / `paladin-ports` dependency allowlists** — declared 6 and 7, shipping 14 and
  10. The architectural invariant holds; this is document-versus-code drift needing ARCH-03(b) to
  choose a direction. *2026-10-24, Phase 46: fixed -- ADR-0015 re-measured at 14 / 12 and pinned by `scripts/check-dependency-allowlist.sh`; WINDOWS row 82.*

## Roadmap Extension Protocol

**The ingest is complete.** Five runs covered all 263 documents in `.project/` — 199 classified
(188 prose + 11 task lists) and 64 `tasks-*.md` measured deterministically. **There is no run 6.**
This section is retained because the rules below still govern any *future* addition to this
roadmap, from any source.

This roadmap is **appended to**, not restructured.

1. **Do not renumber or rewrite Phases 1-16.** Phases 1-4 are Milestone 1 close-out; 5-6 are
   Milestone 2-3; 7-8 are Milestone 4-6; 9-11 are Milestone 7-8; 12-16 are Milestone 9-12 +
   Deferred-QA. New phases start at **Phase 17** and continue upward. Use decimal insertions (e.g.
   2.1) only for urgent work that must execute *between* existing integer phases.

2. **Keep the milestone-grouped form.** Add a row to the `## Milestones` table, a labelled block
   under `## Phases`, and a new expanded `## Phase Details` section for the incoming phases. Wrap
   **only genuinely completed or superseded** milestone sections in a `<details>` block labelled
   with their milestone and status. Keep the `### Phase N: Name` header format verbatim.
   **`<details>` is a scope signal, not a rendering choice: GSD's roadmap parser strips every
   `<details>` block before phase lookup** (`stripShippedMilestones` →
   `markdown-sectionizer.stripTaggedBlocks`), so any phase wrapped in one is invisible to
   `roadmap.get-phase`, `roadmap.analyze`, and every workflow built on them — `/gsd-plan-phase`
   included. Use a plain bold label line for milestones that are not started or in progress.

3. **Add new requirement ID prefixes; do not recycle. Seventeen are spent**: `RECON-*`, `GAP-*`,
   `QUAL-*`, `REL-*` (Milestone 1); `VERIFY-*`, `CLOSE-*` (Milestone 2-3); `ARCH-*`, `DEBT-*`
   (Milestone 4-6); `SEC-*`, `HARD-*`, `FACADE-*` (Milestone 7-8); `SUPPLY-*`, `ORCH-*`, `WEB-*`,
   `PIPE-*`, `DEFER-*`, `DOCS-*` (Milestone 9-12 + Deferred-QA). Ingested `REQ-*` IDs are stable
   merge keys — match on them rather than re-deriving. **Extending an existing requirement in place
   is preferred to creating a near-duplicate**: run 4 extended ARCH-01, DEBT-01 and DEBT-03; run 5
   extended DEBT-01 again (six stale references became nine) and *corrected* SEC-01. Record the
   extension at the requirement and in the footer.

4. **Expect supersession, and record the chain.** **Zero locked decisions exist across the whole
   corpus** (0 ADR, 0 SPEC across 199 classified documents), and later milestones deliberately
   restructure earlier ones. Run 2 produced eight documented supersessions of run-1 requirements;
   run 3 produced eleven more, including the entire monolith → workspace path migration and one
   requirement a later milestone reversed outright; run 4 produced eleven more still — and the first
   case of a **document superseding another document by name**,
   `facade-cleanup-RECONCILIATION-2026-06-04.md`; run 5 produced twelve more, including the first
   case of a later run **correcting an earlier run's direct code verification**. See *Superseded but
   preserved* in `REQUIREMENTS.md`. **Relocation is not contradiction.** An ADR arriving later
   outranks anything asserted in these phases; record the supersession in `PROJECT.md` Key Decisions
   rather than silently editing a phase.

5. **Re-check the ledgers, not the phases.** If a later document claims earlier work is incomplete,
   verify against shipped code and update the relevant as-shipped ledger in `REQUIREMENTS.md`.
   Precedence for this project is **shipped tree > `.planning/codebase/` map >
   `intel/code-verification.md` > PRD > DOC > task-list checkbox.**

6. **Checkbox counts cut both ways — verify each one.** The five-run record is conclusive: counts
   understated shipped reality (runs 1-2), were accurate once and overstated once (run 3), were
   contradicted outright (run 4), and were vacuous or nonexistent (run 5). **Never convert a count
   into a requirement without checking the tree.** The trustworthy remaining-work signal in this
   corpus is the **three deferred registers** — Milestone 8's `deferred-items.md` and
   `deferred-features.md` (whose every verifiable claim matches the tree exactly, including a
   `println!` residue count exact to the occurrence), and `Deferred-QA-CICD-Completion` with
   `DEFERRED_COVERAGE.md` (whose *scope* is real and largely unbuilt, but whose *paths and numbers*
   need re-measurement) — plus the verified defects in `intel/code-verification.md`.

7. **Path claims in old PRDs are historical, including some of the newest ones.** Every
   `src/core|application|infrastructure` path in the run-1 and run-2 corpus predates the workspace
   decomposition; several run-3 paths were moved again by Milestone 6 or 8; and **four run-5
   requirements — written in June 2026 — name paths that were already gone**. Resolve current
   locations through `.planning/codebase/` or the tree, never through a PRD.

8. **Milestone numbers in source documents are not always milestone numbers.** Four instances
   exist: the M4-M6 overviews number themselves by refactoring tier, the M3 release notes assign
   Epics 19-23 to four M2 features, PRDs cross-reference "Milestone 1 / Epic 2" meaning M4 Epic 2,
   and the M7 overview titles itself "Milestone 4". In all cases the directory / task-list numbering
   is authoritative here. **A fifth was predicted in run 5 and did not occur** (ORCH-05).

9. **The Milestones 8-11 dependency graph is spent.** It described M8 → M9 **HARD**, M8 → M11
   **HARD** on path stability with M11 Epics 3-4 waiting on M9 Epics 1-3, M9 → M11 **HARD** on API
   stability, and M8 → M10 **SOFT**; critical path M8 → M9 → M11 Epics 3-5 = 11-17 sprints, M10
   entirely off it. **Run 5 confirms every dependency was honoured and every release gate was cut**
   — v0.3.0, v0.4.0, v0.5.0, v0.6.0. Keep its dependency semantics and release-gate criteria as a
   pattern; the schedule is history.

---
*Roadmap created: 2026-07-30 (ingest run 1 of 5 — `.project/Milestone_1-MVP`, 36 docs)*

*Extended: 2026-07-30 (ingest run 2 of 5 — `.project/Milestone_2-Missing_features` +
`.project/Milestone_3-Completion`, 45 docs; Phases 5-6 added, Phases 1-4 unchanged)*

*Extended: 2026-07-30 (ingest run 3 of 5 — `.project/Milestone_4-Refactor-Crates-Features` +
`.project/Milestone_5-Workspace-Decomposition` + `.project/Milestone_6-Architectural-Refinements`,
32 docs; Phases 7-8 added, Phases 1-6 unchanged. Three earlier requirements were **narrowed** by
shipped-code verification rather than renumbered — RECON-02, RECON-03 and GAP-07 — and REL-02
gained the exact edition state.)*

*Extended: 2026-07-30 (ingest run 4 of 5 — `.project/Milestone_7-Production-Hardening` +
`.project/Milestone_8-Facade-Cleanup-Shim-Resolution`, 40 docs; **Phases 9-11 added, Phases 1-8
unchanged and unrenumbered.** 16 new requirements: SEC-01 … SEC-05, HARD-01 … HARD-07,
FACADE-01 … FACADE-04. ARCH-01, DEBT-01 and DEBT-03 were **extended in place** rather than
duplicated. The Milestone 4-6 detail section was wrapped in a `<details>` block per protocol
item 2; the `### Phase N:` headers are unchanged.)*

*Extended: 2026-07-30 — **INGEST RUN 5 OF 5, FINAL. THE INGEST IS COMPLETE.**
`.project/Milestone_9-Classic-Orchestrator-Completion` +
`.project/Milestone_10-CI-Hardening-Release-Automation` +
`.project/Milestone_11-Documentation-Overhaul-Publish` + `.project/Milestone_12-Web-API` +
`.project/Deferred-QA-CICD-Completion` + `.project/project-management`, 46 docs.
**Phases 12-16 added; Phases 1-11 unchanged and unrenumbered.** 24 new requirements:
SUPPLY-01 … SUPPLY-03, ORCH-01 … ORCH-05, WEB-01 … WEB-04, PIPE-01 … PIPE-05, DEFER-01 … DEFER-03,
DOCS-01 … DOCS-04. DEBT-01 was **extended in place** a second time (six stale references became
nine) and shed its four `actions-rs` references to PIPE-04; SEC-01 was **corrected in place** —
run 4's `deny.toml`-out-of-sync finding is withdrawn, and SUPPLY-01/SUPPLY-02 carry the corrected
scope. The Milestone 7-8 detail section was wrapped in a `<details>` block per protocol item 2, and
the Overview was rewritten so this file reads as one roadmap rather than five appended fragments;
every `### Phase N:` header is unchanged and verbatim.
**Cumulative: 263 documents covered, 554 requirements, 86 forward requirements across 16 phases,
60 variant entries across 30 groups, 69 warnings, 0 blockers, 0 locked decisions, 11 ADR
candidates.***

*Corrected: 2026-07-30 (structural defect, no scope change). Runs 3, 4 and 5 wrapped the
**not-started** Milestone 1, 2-3, 4-6 and 7-8 detail sections in `<details>` blocks, citing
protocol item 2 — but item 2 reserves that wrapper for **completed or superseded** milestones, and
its claim that "downstream tooling parses it, including inside `<details>`" was false. GSD's
roadmap parser strips every `<details>` block before phase lookup, so **Phases 1-11 were invisible
to `roadmap.get-phase` and every workflow built on it**; `/gsd-plan-phase 1` failed with
`malformed_roadmap`. The four wrappers were replaced with plain bold label lines matching the
Milestone 9-12 form already used in this file, and protocol item 2 was corrected to state the
parser contract. **No phase, requirement, goal, success criterion or `### Phase N:` header was
changed** — only the four `<details>`/`<summary>`/`</details>` wrapper lines were removed. All 16
phases now resolve.*

*Extended: 2026-08-15 — **first forward addition, not ingest-derived.** Phase 17 (Additional LLM
Provider Adapters) added under a new **Provider Expansion** milestone label, per *Roadmap Extension
Protocol* item 1 ("New phases start at Phase 17 and continue upward"). Phases 1-16 unchanged and
unrenumbered; every `### Phase N:` header is verbatim. One new requirement prefix — **`PROV-*`**
(PROV-01 … PROV-04) — the eighteenth, recycling none of the seventeen spent. The phase leads with a
**provider-selection study** rather than a build list: which candidates qualify is itself the first
deliverable, and PROV-02's size is set by PROV-01's verdicts.*

*Closed: 2026-09-01 — **v0.9.0 Security Tooling shipped** (Phases 18-21, 25 plans, 20/20
requirements). Phase detail moved to `milestones/v0.9.0-ROADMAP.md` per protocol item 2; the
`<details>` wrapper above is the completed-milestone form the parser strips. Phases 1-21 are now
all shipped; the next milestone starts at Phase 22.*

*Extended: 2026-09-01 — **v0.10.0 "Durable Agent Execution Runtime" roadmap created.** Phases
22-29 added under a new milestone label, forward work sourced from the user-authored design corpus
in `.project/v0.10.0/` (program overview `00`, epic PRDs `01`-`07`, traceability matrix `08`)
rather than the historical `.project/Milestone_*` ingest — the same pattern as Phases 17-21. Eight
new requirement ID prefixes — the nineteenth through twenty-sixth, recycling none of the eighteen
spent: `ENG-*`, `CF-*`, `HITL-*`, `FT-*`, `RT-*`, `PLAT-*`, `OBS-*`, `SHIP-*` (45 requirements).
Phase order follows the program's stated dependency chain (overview §2): 22 (ENG) is the keystone;
23 (CF) depends on 22; 24 (HITL) depends on 22+23; 25 (FT) depends on 22+23 (FT-04's E2E-3 needs
CF-03/Muster); 26 (RT) is mostly standalone, depending only on 22; 27 (PLAT) depends on 22+24;
28 (OBS) depends on 22's trace seam and 27's WarGraphDoc; 29 (SHIP) is the program-gates/release
phase, depending on all of 22-28. Phases 1-21 unchanged and unrenumbered; every `### Phase N:`
header is verbatim.*

*Extended: 2026-09-14 — **v0.10.0 extended with Phases 30-33 "Token Economy"** before the
`0.10.0` tag is cut. Forward work sourced from the handoff planning corpus in
`.project/Milestone_13-Token-Economy/` (overview + Epics 1-4), authored 2026-09-14 from the
downstream Web3 Security Paladin repo's token-economy systems analysis (findings F1-F8, decisions
D-1…D-9). Four new requirement ID prefixes — the twenty-seventh through thirtieth, recycling none
of the twenty-six spent: `VOCAB-*` (7), `ACCT-*` (5), `PRIM-*` (5), `COMM-*` (4) — 21
requirements. Phase order follows the overview's dependency graph (§2): 30 (docs) can land alone
and first; 31 (accounting) is the keystone; 32 depends on 31; 33 depends on 32. **Three
scope-time amendments to the source PRDs, recorded here rather than silently applied:** (a) the
PRDs target `v0.11.0`; the operator's instruction is that this work is still part of the
**v0.10.0** release, which is possible because Phase 29 bumped `0.10.0` on the feature branch
without a tag (Phase 29 D-18/D-21) — so Phase 33 gains COMM-04, re-sealing the Phase 29 release
gates; (b) the PRDs' clean-break policy (overview §5.1: drop `Commissary::new`'s
`is_exact_counter`, remove the legacy `TokenCounter`/`TokenCounterFactory`, change the token
carriers outright, no shims) **supersedes the v0.10.0 corpus rule X-03** ("deprecations allowed,
removals are not, before v0.11.0") for Phases 31-33 only — Phase 30 gains VOCAB-07 to record that
supersession as an ADR per protocol item 4; (c) Epic 2's goals bullet ("keep a `token_count`
accessor for one release as a deprecation shim") contradicts its own R3 and §5.1 — R3 wins, no
shim (ACCT-02) — and Epic 4 R3 (wire `HistoryTrimmer` to the shared resolver) duplicates Epic 3 R4,
so it lives once, in Phase 32 (PRIM-04), with Phase 33 keeping only the regression check.
**Treasurer (Milestone 14, `.project/Milestone_14-Treasurer/`) is reserved by Phase 30's ADR and
not roadmapped** — operator-confirmed deferral; it depends on Phase 31 and is the natural first
phase of the next milestone. Phases 1-29 unchanged and unrenumbered; every `### Phase N:` header
is verbatim.*

*Extended: 2026-09-17 — **v0.10.0 extended with Phases 34-37 "Release Readiness"** before the
`0.10.0` tag is cut. Operator-instructed, not corpus-sourced: with all 13 phases verified, the
pre-tag review found the mdBook not updated for the milestone's changes, the rustdoc corpus failing
CI's zero-tolerance "Check documentation" step (73 carried `cargo doc` warnings per
`33-CI-EVIDENCE.md` row 26; 14 unresolved intra-doc links under `--all-features`, `WINDOWS.md`
#36), and the examples likely stale against the Phase 22-33 API — with the gap possibly reaching
back into v0.9.0. Phase order: 34 audits first (read-only, producing the inventory that scopes 35
and 36); 35 (mdBook) and 36 (rustdoc + examples) are independent siblings that both depend on 34
and may run in parallel; 37 (release) depends on both and repeats the Phase 33 gate re-seal on the
final commit before the merge, the tag and the crates.io publish. Requirement IDs are deferred to
planning — one new prefix will be needed (the thirty-first; `DOCS-*` is spent) — and Phase 37 may
extend SHIP-04 in place per protocol item 3. Phases 1-33 unchanged and unrenumbered; every
`### Phase N:` header is verbatim.*

*Extended: 2026-09-24 — **v0.11.0 "Treasurer Spend Governance" roadmap created.** Phases 38-47
added under a new milestone label, forward work sourced from `.project/Milestone_14-Treasurer/`
(overview + Epic 1 PRD `prd-treasurer-spend-governance.md`, R1-R6) plus the supporting scope in
PROJECT.md *Current Milestone* and `.planning/research/SUMMARY.md` (2026-09-24) — the same
operator-instructed, not ingest-derived pattern as Phases 17-37.1. The PRD's open operator question
is answered: full governance (per-tenant + per-API-key), operator-confirmed 2026-09-24. Seven new
requirement ID prefixes — the thirty-second through thirty-eighth, recycling none of the
thirty-one spent: `PRICE-*` (3), `LEDGR-*` (4), `TENANT-*` (2), `ALLOW-*` (5), `PACE-*` (5),
`LEGACY-*` (4), `STORE-*` (3) — 26 requirements. `PLAT-*` (07-09), `OBS-*` (05), `CURR-*` (22-25)
and `SHIP-*` (07) are extended in place, not new prefixes — 9 requirements. 35 v1 requirements
total, mapped 1:1 to 10 phases with 100% coverage validated. Phase order follows the research
summary's dependency chain: 38 (pricing/cost, plus the two gating design decisions — the mid-run
enforcement attachment point across `WarEngine` and `PaladinExecutionService`, and derive-on-read
vs running-balance ledger model) is the keystone; 39 (ledger) depends on 38; 40 (tenant identity +
PLAT-07) is sequenced before enforcement but has no content dependency on 39; 41 (admission
enforcement) depends on 39+40; 42 (mid-run halt + PLAT-09) depends on 38's design decision and 41's
Treasurer facade; 43 (rate pacing) is parallel-schedulable, depending only on 38's design seams; 44
(legacy clean-break) and 45 (RustFS + platform/observability) are sequenced after the Treasurer
feature phases to avoid diff conflicts; 46 (docs/hygiene) and 47 (release) close the milestone.
Phases 1-37.1 unchanged and unrenumbered; every `### Phase N:` header is verbatim.*

*Closed: 2026-10-27 — **v0.11.0 "Treasurer Spend Governance" shipped and archived.** Phases 38-51
(15 phases: the ten roadmapped 2026-09-24 plus Phase 48 added 2026-10-12, Phases 49-51 added
2026-10-14 from the three web3sec handoffs, and Phase 50.1 inserted 2026-10-19 from the fourth) are
collapsed above and archived in full under `milestones/v0.11.0-*`. Every `### Phase N:` header and
every per-plan checklist is preserved verbatim in the archive. Phases 1-37.1 unchanged and
unrenumbered. The next milestone has not been defined; its phases start at Phase 52.*

*Archived: 2026-11-07 — **v0.11.1 "Dogfood Cleanup" closed.** Phases 52-58 collapsed into a
`<details>` block under `## Phases` (the parser contract of protocol item 2: a shipped milestone is
invisible to phase lookup by design) and their `### Phase N:` detail sections moved verbatim to
[`milestones/v0.11.1-ROADMAP.md`](milestones/v0.11.1-ROADMAP.md); the Milestones row and the
Progress table read shipped; no phase, requirement, goal or success criterion was changed. The next
milestone's phases start at **Phase 59**.*

*Extended: 2026-12-02 — **v0.12.0 "Hardening, Provider Completion and Local Embeddings" roadmap
created.** Phases 59-71 added under a new milestone label, forward work sourced from the 47 pending
todos in `.planning/todos/pending/` (the Phase 58 re-home register among them), PR #68
(`feature/local-embeddings`) and `.planning/research/SUMMARY.md` (2026-12-02) — the same
operator-instructed, not ingest-derived pattern as Phases 17-58. Six new requirement ID prefixes,
recycling none spent: `GATE-*` (9), `HYG-*` (9), `ZAI-*` (6), `RESP-*` (10), `EMBED-*` (10),
`MODEL-*` (5, renamed from `REG-07…11` at approval because v0.11.1 spent `REG` on Register
Hygiene). The other 43 requirements extend existing series in place per protocol item 3:
`SEC-06…20`, `FIXES-04` and `07…12`, `ENTITY-06…08`, `REASON-08…10`, `PROV-05`, `CIREL-11…12`,
`DOCS-09…15` and `SHIP-11…15`; `FIXES-04`, `PROV-05` and `DOCS-09` keep the IDs under which
v0.11.1 deferred them. 92 v1 requirements mapped 1:1 to 13 phases with 100% coverage validated.
Phase order follows the research summary's dependency chain: 59 (owner-decision ADRs and gate
repair) gates everything; 60 (`rmcp`, the only live advisory exposure and MSRV-neutral), 61
(durable-runtime fixes) and 62 (base-layer retirement, Option C) precede 63 (`sqlx` + MSRV 1.94, one
step), then 64 (`utoipa` trio and register close-out), then 68 (local embeddings on the settled
lockfile); the provider track 65 (z.ai) → 66 (Responses wire) → 67 (registry, pricing and
reasoning budget) runs from 59 in parallel with that chain; 69 and 70 split the hygiene backlog by
theme (credentials and configuration; CI evidence and documentation) instead of carrying it as one
phase; 71 releases last after an rc rehearsal. Phases 65 and 66 keep their operator-gated live
probes (ZAI-05, RESP-09) inside the phase as human-gated tail plans, and the FIXES-07 mechanism is
left to Phase 61's discuss step. Phases 1-58 unchanged and unrenumbered; every `### Phase N:`
header is verbatim.*

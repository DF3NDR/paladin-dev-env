# Paladin

## What This Is

Paladin (root crate `paladin-ai`) is a Rust workspace that provides an enterprise AI
orchestration framework: autonomous agents (**Paladins**) coordinated through eight multi-agent
patterns (**Formation** sequential, **Phalanx** concurrent, **Campaign** DAG, **Chain of
Command** hierarchical, **Conclave** expert synthesis, **Council** group discussion, **Grove**
tree-based routing, **Maneuver** Flow DSL), assembled behind hexagonal ports so that pluggable LLM
providers (OpenAI, Anthropic, DeepSeek, Mock), MCP tool servers, short-term conversation memory
(**Garrison**), long-term semantic memory with RAG (**Sanctum**), multi-modal vision
(**Sentinel**), state persistence (**Citadel**), output formatters (**Herald**), a CLI
(**Armory**) and an HTTP API are all swappable adapters.

Its audience is Rust developers and teams embedding agent orchestration inside their own
services — not end users of a hosted product.

The product **already works**. It is a brownfield project at v0.7.0 (**amended at the v0.9.0
close, 2026-09-01**: the manifests now read `0.8.0`, all eleven publishable crates are live on
crates.io at `0.8.1-rc.x` prereleases via OIDC Trusted Publishing, and the release pipeline has
had its first fully-green end-to-end run — the next real release sets the next version) with a
Cargo workspace of
**ten library crates** (`paladin-core`, `paladin-ports`, `paladin-battalion`, `paladin-herald`,
`paladin-llm`, `paladin-memory`, `paladin-storage`, `paladin-notifications`, `paladin-content`,
`paladin-web`) plus a `doc-examples` crate and the root facade package `paladin-ai`, 22 runnable
examples, an HTTP API with OpenAPI and SSE streaming, a `paladin-server` binary, a multi-arch
Docker image and reference Kubernetes manifests. (**Amended by Phase 4, dated 2026-08-03, citing
`04-release-measurement.md`**: "22 runnable examples" traces to a Milestone 1 Epic 10 validation
report ("22/22 examples compiling") and is stale — the shipped tree carries **47** `.rs` files
under `examples/`, 4 of them declared `[[example]]` targets gating on non-default features
(`vision`, `content-processing`, `web-server`); no crate under `crates/` ships its own
`examples/` directory. The shipped tree outranks an ingested count under this project's precedence
order. The gate REL-05 now expresses is "every example target builds", not a count.) *(Corrected 2026-09-18,
Phase 36.1: the 47/4/"no crate" figures above are themselves stale — the tree now
carries **62** `.rs` files under `examples/`, **8** declared `[[example]]` targets, and
`paladin-llm` ships its own `examples/` directory
(`crates/paladin-llm/examples/live_vendor_smoke.rs`); no other crate under `crates/` does.)*

**Amended at the v0.10.0 close, 2026-09-23:** the workspace reads `0.10.1` and **twelve publishable
crates** (`paladin-ai`, `paladin-ai-core`, `paladin-ports`, `paladin-battalion`, `paladin-herald`,
`paladin-llm`, `paladin-memory`, `paladin-storage`, `paladin-notifications`, `paladin-content`,
`paladin-web` and the new `paladin-eval`) are live on crates.io at `0.10.1` via Trusted
Publishing (tag `v0.10.1`, release run `35659477719`). Paladin is now a **durable agent execution
runtime**, not only a pattern library: a cyclic superstep engine (`WarGraph`/`WarEngine`) over
typed shared state (**Battlefield**) that checkpoints every superstep (**Waypoint**, in-memory /
SQLite / Postgres) and resumes with zero re-execution; node-driven control flow (`Directive`,
**Muster** fan-out, nested Battalion subgraphs); human-in-the-loop pause/resume (**Parley**) with
replay and fork (**Chronicle**); per-node fault tolerance (**Aegis**, `Transience`, provider
fallback, node caching); an execution-middleware agent runtime with long-term memory (**Vault**)
and structured output; a background-run platform API (`POST /v1/runs`, durable queue, worker pool,
versioned assistants, schedules, signed webhooks); a machine-consumable trace stream with log /
OTel / SSE sinks and the `paladin-eval` regression harness; and lossless token accounting with
context rationing through the **Commissary**. `MIGRATION.md` §9 is the consumer's upgrade record.

**Amended at the v0.11.0 close, 2026-10-27:** the workspace reads `0.11.0` and all twelve
publishable crates are live on crates.io at `0.11.0` on one tag (`v0.11.0`, merge commit
`70657919`, release run `40396108246`). The provider list above is stale: **nine** LLM providers
ship (OpenAI, Anthropic, DeepSeek, Gemini, Kimi, Qwen, Grok, Ollama and OpenAI-compatible, plus
Mock), each built from configuration through `LlmProviderFactory::create_from_config` against a
dated per-model `ModelProfile` registry, with a provider-neutral `ReasoningEffort` sent exactly in
each vendor's wire form or refused before HTTP. Paladin now also **governs spend**: an
output-side **Treasurer** prices every call in the operator's currency (exact i64 nano-units,
operator-only price table), settles it into a durable spend ledger (`TreasuryLedgerPort`:
in-memory / SQLite / Postgres) attributed to tenant and API key, refuses a run at admission when
a rolling allowance is exhausted (`429 allowance_exhausted`), halts an in-flight run resumably at
its next superstep boundary (`SpendGuard`, typed `halt_reason`), and paces outbound calls against
provider 429s through **Cadence** (in-process, Redis-shared, outage-resilient, with a fenced
stampede lock). The base wrapper is `Entity<T>` ("node" means only a graph vertex, ADR-0060), the
legacy Battalion error/retry/timeout surfaces are gone in favour of `BattalionConfig.aegis`, the
dev/test object store is RustFS, and `MIGRATION.md` section 10 (v0.10.1 → v0.11.0) sits above the
frozen §9 record. The only downstream consumer's surface is pinned by a compile-time muster.

**Amended at the v0.11.1 close, 2026-11-07:** the workspace reads `0.11.1` and all twelve
publishable crates are live on crates.io at `0.11.1` on one tag (`v0.11.1`, merge commit
`251303bcd`, release run `42304251278`) — a patch release: no public Rust signature or type
changed, and `MIGRATION.md` §11.8 tells a `0.11.0` consumer it moves without changing source (the
one runtime caveat: nine config types no longer serialise their credential fields, M-B-48…M-B-52).
What changed is what a first user meets: tenant isolation now covers threads, forks, cancels and
job reads as well as runs (a thread belongs to the tenant of its earliest attributed run,
ADR-0063); the server refuses an unexpanded `${VAR}` API key, an invalid configuration and a
configured-but-unattached Treasurer at boot; the startup log and every config type's `Debug` are
credential-free; no published crate panics from an unfinished stub; every copyable install pin,
version label and model id in README, `docs/src`, `k8s/` and `examples/` is held to the tree by a
gate (`check-version-strings`, `check-doc-models`); the CI semver job checks all twelve crates
against the published baseline at patch; and the release body can be any size. The "22 runnable
examples" and provider counts above remain amended as noted; nothing else in this section drifted.

## What This Planning Corpus Is

**A historical record of twelve shipped milestones, plus a verified-defect and deferred-work
forward scope. Not a greenfield plan, and not a backlog.**

The ingest is complete: five runs covered all **263** documents in `.project/` — **199** classified
(188 prose documents + 11 task lists) and **64** `tasks-*.md` measured deterministically by
`intel/task-completion-state.md`. That produced **554 requirements**, **103 context topics**,
**0 blockers**, **69 preserved competing variants** and **0 locked decisions**.

Nine of the twelve milestones are at or above 98% complete by checkbox, and every one of them is
corroborated or exceeded by the shipped tree. **The forward scope in `.planning/` exists because
five runs of direct code verification found a small number of things that are genuinely broken,
genuinely unbuilt, or genuinely undecided** — not because the milestones are unfinished:

- **Verified defects** — a permanently red `api-surface` CI job, a duplicate `cargo audit` job that
  falsifies a completed milestone's own success metric, zero `#[deprecated]` annotations against a
  requirement that demands them, disabled port doctests, three CLI dependencies leaking into
  library builds, three `TokenUsage` structs where the record names one, a capability flag that
  over-reports.
- **Genuinely unbuilt** — `Deferred-QA-CICD-Completion` Epics 25-29, the only ingested epic-set in
  the corpus verified open *item by item* rather than inferred.
- **Genuinely undecided** — the token mechanism, the multi-replica token store, the licence
  posture, the leaf-crate dependency rule, the PDF capability, the `cargo doc` bar, the
  `AgentProvisioner` placement, and the fate of a 311-line architecture document.

**The arc has a shape worth naming.** M1-M3 built capability. M4-M8 dismantled and rebuilt the
structure that capability lived in, at considerable cost and with almost no feature work. M9
finished the half of the platform M4-M8 had left alone. M10-M11 made it releasable and documented.
M12 exposed it over HTTP — and it exists because M11's documentation epic wrote down a capability
gap instead of papering over it.

*(Corrected by ingest run 3: this file previously said "9-crate workspace", and the Milestone 5/6
source documents assume six. The tree was read directly — `crates/` holds eleven directories, ten
of them library crates. **Closed by ingest run 4:** all ten now have an ingested requirement.
`paladin-storage`, `paladin-notifications`, `paladin-content` and `paladin-web` come from Milestone
7 Epic 1's extraction PRD and its cost-benefit gate; `paladin-herald` was created by the 2026-06-04
facade-cleanup reconciliation rather than by any PRD — inside an Epic whose non-goals named it as
out of scope — which is exactly why no ingested requirement described it and why the "9 crates"
figure was wrong. **Closed completely by ingest run 5:** the last shipped subsystem without an
ingested requirement — Milestone 12's Axum HTTP API surface, including auth, rate limiting, OpenAPI
and SSE streaming — now has 34 requirements across seven Epics. **Every shipped subsystem in this
workspace now has at least one ingested requirement behind it.**)*

## Core Value

A Rust developer can compose and run multi-agent workflows against any supported LLM provider
through stable port abstractions — without their own domain code depending on a provider,
transport, or storage implementation.

## Success Metric (derived — not user-specified)

No developer-facing success metric was supplied. This one is derived strictly from the
measured evidence in the ingest set (`Epic_10/task6.0-validation-report.md`, dated
2026-01-27; `unit-test-improvements/COVERAGE_ANALYSIS.md`; and
`Milestone_3-Completion/RELEASE_NOTES_MILESTONE_3.md`):

**On a clean clone of the release branch, `cargo fmt --check`, `cargo clippy -- -D warnings`
and `cargo test --workspace` all pass with zero failures and zero warnings — and `cargo llvm-cov`
reports a coverage figure at or above whichever gate this project records, up from the measured
60.88% unit / 67.79% integration Milestone-1 baseline and the ~78% overall figure reported at
Milestone 3.**

Why not something more ambitious: the evidence supports claims about build, lint, test and
measured-coverage state. It does not support performance, throughput, or onboarding-speed
claims. The Milestone-1 benchmark suites were disabled; benchmarks now exist per-crate but no
baseline document has been produced, so no verified performance number exists. The
"< 15 minutes to first working agent" figure in Epic 10's PRD and the "90% of new users run
their first agent within 5 minutes" figure in Epic 18's PRD were both never measured. Those
remain documented *targets*, tracked in Phase 3 and Phase 4 respectively — not the current metric.

Reported test totals are deliberately excluded from the metric: across the corpus they run
999 → 1,292 → 1,674 → 1,628 → 853, i.e. not a monotonic series, so no single figure is
trustworthy enough to anchor a gate.

## Current State

**Milestone v0.11.1 "Dogfood Cleanup" shipped — tag 2026-11-06, closed 2026-11-07.** 7 phases
(52-58, integer phases only; no insertion, no mid-milestone extension), 84 plans, 172 tasks, 11 days
from roadmap to tag (2026-10-27 → 2026-11-06; 443 commits on the release PR #64 per GitHub after
PRs #61 and #62, `70657919` → `84686acfb` → `8b23cb4c5` → `251303bcd` → `6082a787e`). 52/53
requirements satisfied; FIXES-04 (`RunStatusValue::Cancelled`) re-homed to the next minor by Phase
55 D-05 and deliberately unticked. All 7 `VERIFICATION.md` files `passed`; audit **`passed`** —
the first in this corpus — 0 gaps, 6/6 integration seams, 4/4 E2E flows, 6/6 pre-tag phases
Nyquist-compliant, `tech_debt: []`, with the 135-row disposition register at 52 fixed / 37 waived /
46 re-homed and 0 failures. Released on **one tag**: `v0.11.1` on merge commit `251303bcd`
(2026-11-06, run `42304251278`) published all twelve crates at `0.11.1` through Trusted Publishing,
GitHub Release with 10 assets, keyless scratch-crate smoke green — the second consecutive release
needing no patch. Closeout type `override_closeout` (0 unverified phases; 45 open artifacts
acknowledged, all pending todos, 41 of them the dated re-home register Phase 58 wrote by design).
Archived: `milestones/v0.11.1-ROADMAP.md`, `v0.11.1-REQUIREMENTS.md`,
`v0.11.1-MILESTONE-AUDIT.md`, `v0.11.1-phases/`. Quality at close: CI line coverage 92.86 % on the
release PR head (floor 82 %, ADR-0006), `make test` 5593/0 on the Phase 57 head (full workspace
and MSRV legs CI-attributed at the re-seal), `make security` green with four `zip` RustSec
advisories carried as exceptions re-dated to 2027-03-31, one new ADR (0063) plus ADR-0033/0056/0058
amended in place, `WINDOWS.md` `open_count: 0` (108 rows), review register 51 findings / 0 open,
rustdoc 0 diagnostics with no crate-level suppression, MSRV 1.88. Full record: `MILESTONES.md`.
Next: `/gsd-new-milestone` — new phases start at **Phase 59**.

Before Phase 58, Phase 57 sealed the registers on 2026-11-05: `WINDOWS.md` `open_count: 0` (108 rows), zero undispositioned review warnings held by
`scripts/check-review-dispositions.sh`, the three diagnosed debug sessions archived, the Phase 40
judgment read recorded, the four `zip` RustSec exceptions re-dated to 2027-03-31, `make security`
green, `make test` 5593/0 on the head. Open items carried into Phase 58: code-review CR-01 (run
worker status-before-outcome write order), WR-01/WR-02, and the red `Generated SDK Clients smoke`
CI job. Those carried items were dispositioned in Phase 58 (`58-AUDIT-DISPOSITIONS.md`, 135 rows, 0 failures).

**Milestone v0.11.0 "Treasurer Spend Governance" shipped — closed 2026-10-27.** 15 phases
(38-51, with 50.1 inserted; Phases 48-51 added mid-milestone from a code survey and three web3sec
handoffs), 174 plans, 281 tasks, 34 days (2026-09-24 → 2026-10-27; 1,126 commits on the release
PR #59 per GitHub, `df24689c` → `70657919` → `a49200da`). 63/66 requirements satisfied;
ADOPT-01…03 superseded at source by the owner's 2026-10-14 scope cut and deliberately unticked.
All 15 `VERIFICATION.md` files `passed`; audit `tech_debt`, 0 gaps, 8/8 integration seams wired,
8/8 E2E flows, 15/15 phases Nyquist-compliant. Released on **one tag**: `v0.11.0` on merge commit
`70657919` (2026-10-26, run `40396108246`) published all twelve crates at `0.11.0` through Trusted
Publishing — the first release since `0.9.0` that needed no patch. Closeout type
`override_closeout` (0 unverified phases; 9 open artifacts acknowledged — three root-cause-only
debug sessions whose fixes landed in Phase 50, two tooling false positives, four pending todos).
Archived: `milestones/v0.11.0-ROADMAP.md`, `v0.11.0-REQUIREMENTS.md`,
`v0.11.0-MILESTONE-AUDIT.md`, `v0.11.0-phases/`. Quality at close: CI line coverage 92.74 % on
the merge commit (floor 82 %, ADR-0006), `make security` green with three `zip` RustSec
advisories carried as dated exceptions, eleven new ADRs (0052-0062), `WINDOWS.md` `open_count: 13`
(all dispositioned as owned debt in the audit), MSRV 1.88. Full record: `MILESTONES.md`.
v0.11.1 "Dogfood Cleanup" opened 2026-10-27 at Phase 52 (see above).

**Milestone v0.10.0 "Durable Agent Execution Runtime" shipped — closed 2026-09-23.** 19 phases
(22-37.1, with 22.1, 36.1 and 37.1 inserted), 231 plans (228 executed, 3 superseded by Phase
37.1), 574 tasks, 1,678 commits over 23 days (`495483ef..6a08c293`). 88/89 requirements satisfied;
SHIP-05 superseded by SHIP-06 and deliberately unticked. All 19 `VERIFICATION.md` files `passed`;
audit `tech_debt`, 0 gaps, 10/10 integration seams wired, 6/6 E2E flows. Released as two tags:
`v0.10.0` (merge commit `1d4a9724`, 2026-09-18) published 3 of 12 crates before a publish-order
defect the local dry-run could not see stopped the pipeline; `v0.10.1` (merge commit `f7dae267`,
2026-09-21, run `35659477719`) published all twelve, and the three `0.10.0` orphans were yanked
with one register row each. Closeout type `override_closeout` (0 unverified phases; 3 superseded
Phase 37 plans; 2 open artifacts acknowledged — both already deferred by Phase 36.1). Archived:
`milestones/v0.10.0-ROADMAP.md`, `v0.10.0-REQUIREMENTS.md`, `v0.10.0-MILESTONE-AUDIT.md`,
`v0.10.0-phases/`. Quality at close: 3,708 workspace tests passing, CI line coverage 90.44 %
(floor 82 %, ADR-0006), `cargo doc` at zero warnings under both ADR-0033 bars, 101/101 public-API
entry points with `# Examples` doctests, `WINDOWS.md` `open_count: 0`, MSRV 1.88 measured. Full
record: `MILESTONES.md`. **Next: `/gsd-new-milestone`** — new phases start at Phase 38.

**Phase 46 complete (2026-10-24)** — docs currency & hygiene (CURR-22..25; 14 plans in 6 waves, verification `passed` 4/4). In the tree: the three release pages name the twelve publishable crates and `paladin-eval` carries Trusted Publishing and Credential History rows; root and crate CHANGELOG `[0.10.0]`/`[0.10.1]` heading dates equal the tag dates; `MIGRATION.md` is a two-part guide (frozen section 10, v0.10.1 → v0.11.0, above the byte-identical v0.10 record in section 9) with the semver register gate reading both `9.2` and `10.2` and every live `§9.x` citation retargeted; a Treasurer book page, a `## Treasurer` configuration reference and the Upgrading page lead with v0.11.0; Nyquist files for Phases 22, 24, 28, 29, 30, 34, 36 and 36.1 are `nyquist_compliant`; the three v2 debt lines are WINDOWS rows 80 (waived), 81 (waived) and 82 (fixed by `check-dependency-allowlist`); removed v0.10 `BattalionConfig`/`ConclaveConfig` keys are refused at load (ADR-0059 amended); the Commander warns when Maneuver ignores `aegis.on_error`/`aegis.retry`. Code review: 0 critical, 3 warning, 5 info (`46-REVIEW.md`). **Next: Phase 47, the v0.11.0 crate release.**

**Phase 50.1 complete (2026-10-20)** — consumer-surface-readiness (SURFACE-01..06; 9 plans in 7
waves, inserted from the fourth web3sec handoff). In the tree: the Aegis family (`Aegis`,
`ErrorHandlerSpec`, `TimeoutPolicy`, `StateDelta`, `NodeError`, `NodeErrorSource`, `TimeoutKind`,
`NodeId`, `Transience`) is nameable through the `paladin` facade and prelude; seven `*Config::new`
signatures harmonised to `new(api_key, model)` (Ollama and OpenAI-compatible are the two endpoint-only
exceptions, DR-19) with `with_base_url` / `with_timeout_seconds` on all nine shared knob builders, a
registered clean break; `AnthropicConfig::new` defaults `max_tokens` to 4,096 for every model (D-07);
the consumer-surface muster pins handoff Appendix B, proven red first, in an advisory
`consumer-surface` CI job with a reachable zero-test guard; MIGRATION §9.8 gains the pre-`v0.10.0`
pointers, the no-pacing-without-Cadence recipe, decorator `model_profile` forwarding and the
context-window consequence; `with_cadence` is the facade's pacing-only path; and 51 dated rows from
`50.1-SEED-PROBE.md` (two runs, 2026-10-20) seed `claude-opus-4-8`, `deepseek-v4-pro` and the current
OpenAI / Grok / Kimi / Qwen range under the "measured end to end" rule. Code review iteration 1:
4 warnings, all fixed (`9d0eaa3d`, `ec3fdc92`, `5ebd315b`, `c5bdea75`); WR-03 also made every
adapter's `validate()` require a full `http://` / `https://` prefix, recorded in both CHANGELOGs and
§9.8 at the owner's request before the seal (`aa48314d`). Verification `passed` 6/6, UAT 1/1,
security verified (30/30 closed). Next: `/gsd-discuss-phase 51` (Adjustable Reasoning Effort, plans
against the harmonised `*Config::new` shape).

**Phase 50 complete (2026-10-19)** — provider-parity-config-driven-model-swap (PARITY-01..08; 31
plans: 18 original plus the 13-plan gap-closure set 50-19..50-31, 167 phase commits). In the tree: any
Paladin agent moves between the nine LLM providers by configuration only, or `PaladinBuilder` refuses
at build time naming provider, model and parameter (ADR-0061 amending ADR-0004: refuse an explicit
unsupported value, omit an auto-selected one visibly under `paladin.params_omitted`); the OpenAI
adapter sends the real user turn (`turn::user_turn_text` on all five request builders) and
`max_completion_tokens`; `ModelProfile`/`ParamSupport` in paladin-ports with a dated per-model registry
(`registry/seeded.rs`, 14 ids probed 2026-10-15) that `Commissary::for_model` and the `HistoryTrimmer`
ration against; `LlmProviderFactory::create_from_config` honours every `llm.<provider>` block and the
facade exports all nine adapter/config pairs behind the ADR-0046 features; every adapter shares
`classify_completion` (typed `Refusal`, `EmptyCompletion` on any stop reason), reconciles the vendor
token total (`usage_reconcile.rs`, `paladin.usage_unreconciled`) and bills empty/refused calls through
`BilledUsage` so the Treasurer ledger settles them, including hopped-past fallback hops and failed
Battalion attempts (`IncurredSpend`, `ATTEMPT_SPEND`, `HOPPED_BILLS`); fallback chains send each hop its
own model; the nine-provider swap matrix (52 cases) and the 20-case conformance suite are green; the
credential-gated `live_vendor_smoke` (with `--probe`/`--usage`) and the mdBook "Switching providers"
page ship. Re-verification `passed` 9/9 (6 success criteria + gaps G-50-5a/5b/5c), UAT 14/14, security
verified (0 open), Nyquist validated, code review iteration 2: 0 critical, 4 warnings open for
`/gsd-code-review 50 --fix`. WINDOWS rows 74-76 fixed; row 77 (Grok `cost_in_usd_ticks` cross-check)
stays open as the owner's accepted deferral. Next: `/gsd-discuss-phase 51` (Adjustable Reasoning
Effort, depends on PARITY-02..06).

**Phase 42 complete (2026-10-07)** — mid-run-halt-sse-terminal-status, the enforcement half of the
Treasurer (ALLOW-03, ALLOW-05, PLAT-09; 12 plans in 12 sequential waves, 68 phase commits plus two
review-fix rounds). In the tree: the `WarEngine` consults a `SpendGuard` port at every superstep
boundary and an exhausted allowance halts the run at its next boundary with the Halted Waypoint
kept (`HaltCause::Spend(HaltReason)`, overshoot at most one top-level superstep, ADR-0057); the
typed reason is persisted on the run row (migration 013), served by `GET /runs*` beside
`final_waypoint_id`, carried on the caller's `halted` webhook and on the SSE `done` identically on
the live, degraded and replay paths; a caller cancel streams `done: cancelled` on both routes and a
worker drain emits no terminal event; the Treasurer derives a per-run `TokenBudget` from the
remaining allowance at the model's dearest price and the one existing middleware enforces the
tighter of it and the operator's figure (`StopReason::AllowanceHalted`, 422 `model_unpriced`) on
the HTTP agent routes and worker agent-kind runs, with the option-b gate decision giving a true
stream an informational `halt_reason` when its terminal usage crossed the figure; mid-run warn and
once-per-window halt notices reach the operator through the Phase 41 store (migration 014) and
webhook; the three heralds render one halt line; `tests/treasurer_vocabulary_guard.rs` keeps
`Treasurer` a framework-only word. Verification `passed` (4/4 criteria; the agent-loop
"last checkpoint" clause recorded as an accepted override, D-08: agent-kind runs resume by
resubmission), UAT 2/2, code review 13 findings fixed across two rounds (REVIEW-FIX.md).
Open: `42-SECURITY.md` not yet run; WINDOWS.md rows 64-67 (D-01 race, G2 streamed call, G15
unpriced engine nodes, D-08). Next: `/gsd-secure-phase 42`, then `/gsd-discuss-phase 43`.

**Phase 43 complete (2026-10-09)** — rate-pacing, the pacing half of the Treasurer (PACE-01..PACE-05;
13 plans in 10 sequential waves, 43 phase commits). In the tree: a `CadencePort` output port
(pacing gate + stampede lock + fencing tokens) with in-process, Redis (one atomic Lua script per
operation on the server clock) and resilient (degraded-mode, fail-open lock) adapters behind the
shared contract suite; a gate-not-retry `CadenceLlmAdapter` composed as `Pricing(Cadence(provider))`
at every server composition root, every provider adapter surfacing its first 429 with the typed
`RateLimitExceeded { retry_after, hints }` carrier filled by one header parser (Anthropic names
verified from the official page, OpenAI names by operator attestation, `43-PROVIDER-HEADER-EVIDENCE.md`);
fallback chains pace first and hop last (D-03); `treasurer.cadence` with the `redis` backend and env
overrides; and the `WarEngine` stampede lock around the cache miss-to-put window with a fenced
cache write (ADR-0058). Verification `passed` (5/5 criteria, 0 gaps); two pre-existing
`run_api_wiring` trace-persistence tests fail only in the sandbox and at the pre-phase commit.
Open: `43-SECURITY.md` not yet run; the defaulted `NodeCachePort::put_fenced` reading of D-00d/D-11
awaits operator confirmation (ADR-0058); no shipped composition root attaches the stampede lock.
Next: `/gsd-secure-phase 43`, then `/gsd-discuss-phase 44`.

**Phase 45 complete (2026-09-30)** — rustfs-swap-platform-observability-deviations, resequenced
ahead of Phases 41-44 (D-01) because every later phase's Coverage / Integration / Docker
Integration / Kubernetes Smoke evidence was red on the terminal MinIO pin (STORE-01..03, PLAT-08,
OBS-05; 7 plans in 4 waves). In the tree: every live configuration — CI service containers, the
dev and test compose stacks, the devcontainer, the contract suite's `GenericImage` local mode and
`k8s/rustfs.yaml` (renamed from `k8s/minio.yaml`; single-node `emptyDir`, console off, non-root
uid 10001) — runs `rustfs/rustfs:1.0.0` with its manifest-list digest recorded, `mc` and the
anonymous-read bucket policy are deleted, and the existing `rust-s3` adapter is reused unchanged
in name (`MinioAdapter`/`APP_MINIO_*`) after the 11-case `FileStoragePort` contract suite
(presigned URLs, stateless-token multipart, ETags) went green against RustFS; CI asserts the
compiled-in and passed counts (≥ 11) so the suite can never silently skip. Legacy
`Runnable::Agent` runs now stream live SSE and enqueue signed webhooks through the same
`webhook_delivery_for_outcome` / SSRF-guarded path as graph runs, with exactly one terminal event
(failure text stays on the tenant-scoped `GET /runs/{id}`); `WINDOWS.md` row 31 is closed (fixed
row 60). `LogTraceSink` skips serialisation for a filtered `paladin::trace` target and reuses a
bounded per-thread buffer, `CompositeSink` runs its last child in place; the three-point
benchmark re-measure on the maintainer's machine read +19.36 % (log sink) / +16.19 % (composite)
against PRD 07's ≤ 3 % bar — Verdict AMEND, accepted by the maintainer at UAT test 4, row 61
waived, the I/O-bound re-scope deferred (D-19). ADR-0055 records the store decision; the storage
page is reframed as S3-compatible with a RustFS quick start and a production section (AWS S3,
managed endpoint or MinIO through the same adapter); the RustFS todo is closed. Evidence: CI run
36751442387 (34 jobs green, pod `Ready`, "11 passed"), `45-BENCH-EVIDENCE.md`. Verification
`passed`; UAT 5/5; `45-SECURITY.md` verified (31/31 threats closed, 4 accepted dev/test-credential
risks). Next: `/gsd-verify-work 40` (its blocked UAT item was this CI run), then Phase 41.

**Phase 40 complete (2026-09-30)** — tenant-identity-run-read-scoping, the third v0.11.0 phase
(TENANT-01, TENANT-02, PLAT-07; 6 plans in 4 waves; code sealed at `be3a9030` on 2026-09-29,
verified and sealed 2026-09-30 after Phase 45 delivered the CI run its UAT was blocked on). In the
tree: every `http.auth.api_keys` entry carries a required `tenant` and `bearer_token.tenant` is
required whenever bearer auth is enabled — `AuthConfig::validate` fails closed at boot on a missing
tenant, an empty or duplicate key value, and never prints a key value; `authenticate()` is the only
place a tenant is derived (D-02), so no header, body or query field can assert one. `Principal`
carries `tenant_id` (registered break, MIGRATION.md §9.2 + semver allowlist), every `Run` records
`submitted_by` (`tenant_id`, `api_key_id`) through SQLite `008` / Postgres attribution columns on a
single INSERT, immutable under every later UPDATE, and `LedgerScope::from_attribution` replaces the
`unattributed()` sentinel on both the worker and agent-execute settlement paths. `GET /v1/runs`
scopes inside the keyset SQL on all three adapters (`RunQuery.scope`), and `GET /runs/{id}`,
`/stream`, `/cancel` and `/webhook-deliveries` all pass through the one `load_visible_run` gate
(owner or Admin 200, foreign tenant the identical missing-run 404); a route matrix built from the
router's own OpenAPI document fails on any future `/runs/{run_id}*` route that skips it. Code
review WR-01..WR-04 fixed (`ensure_thread_visible` on `POST /runs {thread_id}` and fork, `permits`
inside `RunSubmissionService::cancel`, generic 500 body, attribution CHECK migration `009`).
ADR-0054 records the decision; `/v1/threads/*` remain deployment-wide by D-14 (WINDOWS.md row 58,
owner Phase 41 or a v0.11 hygiene phase). Evidence: UAT 5/5 (test 4 on ci.yml run 36770517439 —
Postgres contract suites, coverage floor, `e2e_platform_api` all green); `40-SECURITY.md` verified
26/26 threats closed (3 accepted, 1 transferred); verification `passed`. Next: `/gsd-plan-phase 41`.

**Phase 39 complete (2026-09-28)** — spend-ledger, the second phase of milestone v0.11.0
"Treasurer Spend Governance" (LEDGR-01..04; 8 plans in 5 waves, run sequentially on the main
checkout). In the tree: the `TreasuryLedgerPort` (`reserve`/`settle`/`release`/`spend`/
`store_now`) with its domain types in `paladin-core`'s `treasury_ledger` module, three adapters —
`InMemoryTreasuryLedger`, `SqliteTreasuryLedger` (`BEGIN IMMEDIATE`) and `PostgresTreasuryLedger`
(transaction-scoped advisory lock) — backed by a `007` migration in both dialects and proven by one
21-clause contract suite run unmodified on every adapter (the N−1-of-N race and the
concurrent-duplicate-settle clauses included, live against Postgres 16). Settlement is idempotent
on `(run_id, superstep, attempt)` through a partial unique index; the engine path settles once per
superstep attempt at the ADR-0052 boundary (`WarEngine::with_treasury_ledger`, per-model
breakdown, nested Battalion roll-up) and the agent loop once per priced call
(`AgentLoopSettlement::PlatformRunsOnly` never double-counts engine nodes); `RunScope::with_run_id`
carries the Platform run id; the worker hands each engine the persisted `runs.attempt`; the server
builds the ledger from `RunStoreConfig`. Operators read spend with `paladin-cli treasury spend`
(per tenant, API key, run and model over a window) and as ledger-derived `cost` on `GET /runs`,
`GET /runs/{id}` and the agent execute response (`CostDto`); tenant scope is the
`LedgerScope::unattributed()` sentinel until Phase 40. Release records: MIGRATION §9.2 rows,
CHANGELOGs, facade re-export, `.project/current-exports.txt` at 4035 items; every gate green
(`cargo test --workspace` 0 failed, `make clean-code`, `make security`, `make check-gates`,
`make openapi` no drift). Verification `passed` 4/4 with no human items. Next:
`/gsd-discuss-phase 40` (Tenant Identity & Run-Read Scoping).

**Phase 38 complete (2026-09-26)** — design-seams-pricing-cost-producer, the first phase of
milestone v0.11.0 "Treasurer Spend Governance" (PRICE-01..03; 9 plans in 6 waves, run
sequentially on the main checkout). On record: ADR-0052 (mid-run Treasurer enforcement attaches as
a `PricingLlmAdapter` decorator at the `LlmPort` boundary on both run paths, with the halt raised
at the engine superstep boundary and the agent loop's `TokenBudget` cutoff; `build_chain` stays
unwired for the engine) and ADR-0053 (append-only, derive-on-read ledger with reserve/settle/
release row kinds, i64 nano-unit amounts and the `(run_id, superstep, attempt)` settlement key).
In the tree: the `treasurer:` config section with exact decimal parsing and boot-time validation
(`TreasurerConfig`, per-1M-token prices, one ISO 4217 currency, empty by default); the `Cost` /
`PriceTable` / `CostTally` fixed-point value types (i128 intermediates, single half-up rounding,
saturation, `None` never `0`); additive `cost: Option<Cost>` on `LlmResponse`, `PaladinResult`,
`TraceEvent::NodeFinished` and `RunFinished`; `TraceDispatcher::total_cost()`; currency-aware
cost in the markdown, JSON and table heralds; and a production `ExecutionMetadata` producer on
both paths (`ExecutionMetadata::from_run_finished` + `HeraldTraceSink` for the engine, the agent
loop's streamed completion) with the `cost_estimate` rustdoc now reading "produced by the
Treasurer". Public-API changes registered in `MIGRATION.md` §9.2 and the semver-checks allowlist,
CHANGELOG entries written, `.project/current-exports.txt` refreshed (4025 items). Verification
`passed` 4/4; every post-wave `make build` + `make test` gate green (3780 tests at close); code
review found one critical (an early-return path dropping accumulated cost) fixed in-phase, with
two warnings and one info left advisory in `38-REVIEW.md`. Next: `/gsd-discuss-phase 39` (Spend
Ledger).

**Phase 36.1 complete (2026-09-18)** — deferred-items-closure, the inserted Release Readiness phase (CURR-16…21; 14 plans in 6 waves, run sequentially on the main checkout): every unowned entry in the Phase 31, 32, 34, 35 and 36 `deferred-items.md` registers, ledger rows 36-38 and the two `todos/pending/` files is now fixed, waived with a written reason, or re-homed with an owner and a 2026-10-16 re-check date, and `WINDOWS.md` reads `open_count: 0` (55 rows; rows 40-55 minted by this phase, row 39 an accidental executor row waived on the record). In the tree: both `ToolErrorMode::FailRun` arms now sanitize the `ArmamentFailed` reason (row 38); the `cli_isolation` guard asserts the manifest's default feature list and passes under `--all-features`; all 101 public-API entry points carry a `# Examples` doctest (19 added, `?`-style) and `make check-api-examples` gates `clean-code`, pre-push and the CI lint job; the six `docs/src` prose defects are closed and the docs gate is green; PROJECT.md's examples figures, ADR-0033's eight kept rustdoc suppressions, the RustFS v2 line (FUT-10) and the CHANGELOG are recorded. Verification `passed` 6/6 (re-verified after the four code-review fixes), CI run 35329107346 green on every required job (coverage 90.44 % lines), `make api-surface` unchanged at 3959 items. Next: `/gsd-plan-phase 37` (v0.10.0 Crate Release); `/gsd-secure-phase 36.1` and `/gsd-validate-phase 36.1` advisory.

**Phase 34 complete (2026-09-17)** — documentation-currency-audit, the first Release Readiness phase
(CURR-01…05; read-only, every commit `.planning/`-only, proven by `git diff --stat ee1fb160..HEAD -- . ':!.planning'`
empty): one canonical `34-AUDIT.md` (2,377 lines) measures the documentation debt against the Phase 22-33
shipped surface (§1: 91 `SS-nn` rows from the `v0.9.0..HEAD` exports diff, CHANGELOG `[0.10.0]`, MIGRATION §9
and REQUIREMENTS). mdBook: 94 rows — 38 current, 55 stale, 1 missing (the Phase 22 superstep-engine guide,
deferred in Phase 23 and never written); `mdbook build` + linkcheck green, zero orphans. Rustdoc: 143 `RD-nn`
rows — 65 default-feature warnings under the verbatim `ci.yml:63` bar (36 locations recovered by snippet grep
from `//!` module docs) plus 77 `-D warnings --all-features` errors across 8 of 12 crates, swept per crate because
the workspace run aborts non-deterministically; the carried "14 unresolved links" figure was undersized 5.5×.
Examples: 122 `EX-nn` rows — all 60 targets build under the four CI invocations, 5 stale (`http_service_host`
claims the server's router shape; `examples/README.md` omits 11 programs and shows retired `PaladinResult`
fields), 59 Phase 22-33 capabilities with no example. Doctests 462/0. Work lists: Phase 35 gets 60 `MB-nn`
items (missing page first), Phase 36 gets 143 `RD-nn` + 64 `EX-nn` items, set-equality reconciled both ways;
`deferred-items.md` holds 5 non-doc findings (coverage-walk, stale `ci.yml:538` count, the red and unwired
`check-public-api-examples.sh`, PROJECT.md's stale "no crate ships `examples/`" claim, the RustFS evaluation).
9 plans in 9 sequential waves (one canonical file, CONTEXT D-01); verification `passed` 5/5 with content-level
spot-checks; code review skipped (no source files changed); `make test` 3707/0. `/gsd-secure-phase 34` and
`/gsd-validate-phase 34` remain advisory follow-ups; next: `/gsd-discuss-phase 35`.

**Phase 33 complete (2026-09-16)** — commissary-in-tree-adoption, the last Token Economy phase
(COMM-01…04; one clean signature break under ADR-0051): `RagRetrievalService::retrieve_context` returns a
`RagRetrievalResult` (retained memories with post-dispense bodies and `truncated` flags, `shed: Vec<ShedItem>`
labelled by memory UUID, Stockpile accounting) produced by a synchronous `ration` seam over
`Commissary::dispense` with rank-order priorities and a per-call Commissary over synthetic capabilities for
`rag.max_tokens`; `RagRetrievalError` wraps Sanctum/Commissary errors plus a no-clamp `BudgetTooLarge`;
`paladin-memory` takes `paladin-llm` (`default-features = false`) as the workspace's first unconditional
production lateral adapter edge; one shared `rag_omission_marker` is emitted by both renderers with a
counts-only `shed=` log field; a `proptest` over the seam, four named edge tests and the ungated
`rag_commissary` integration test are the F4 production-caller evidence, and both D-19 exit greps are empty
(F6 closed — the Phase 26 D-13 deferral is retired). Release bookkeeping: six empirical semver runs fired
zero lints (tool-coverage gap confirmed for return/parameter-type changes), two `N/A` MIGRATION §9.2 rows,
CHANGELOG `[0.10.0]` entries with the stray `[Unreleased]` bullets folded in, API baseline regenerated. The
Phase 29 release gates were re-run green on evidence head `69500c9b` (`33-CI-EVIDENCE.md`, corpus audit §11
with one unticked human-only tag box; coverage CI-attributed, `cargo doc` 73 pre-existing warnings carried).
6 plans in 5 waves; verification `passed` 25/25; code review 0 critical / 3 warnings / 1 info (advisory,
`33-REVIEW.md`: `ShedItem` missing from the memory prelude, duplicate-id overwrite in `ration` undocumented,
`prompt_tokens` edge undisclosed); `make test` 3704/0. `/gsd-secure-phase 33` and `/gsd-verify-work 33`
remain before `/gsd-complete-milestone v0.10.0`.

**Phase 32 complete (2026-09-16)** — unified-token-primitives (PRIM-01…05, breaking under
ADR-0051): `TokenCounterPort::is_exact` (doc-tested `false` default; `TiktokenCounter` `true`, heuristic inherits)
replaces `Commissary::new`/`from_port`'s caller-supplied exactness flag, with `Stockpile.exact_tally` read live from
the port; the legacy fallible `garrison::TokenCounter` trait and `TokenCounterFactory` are deleted outright and
the four re-export sites narrowed to `TiktokenCounter`; `paladin_llm::window::resolve_context_window` (a
`WindowFallbackPolicy` enum — lenient default vs strict caller-fallback — and a labelled `WindowSource`) is the
one precedence walk behind both `Commissary::new` (strict, error mapped into the unchanged
`UndeclaredContextWindow`) and `HistoryTrimmer::resolve_limit` (lenient; the facade's `LimitSource` is gone), with
six equivalence fixtures committed green before the rewiring; MIGRATION §9.2 gains two `Y` rows with mirrored
allowlist entries plus an unmirrored `paladin-llm | Commissary` row (no cargo-semver-checks 0.50.0 lint covers
inherent-method arity — discovered empirically with `--release-type minor`), CHANGELOG `[0.10.0]` bullets and
the two migration pages; 5 plans in 4 waves, verification 5/5, local coverage 90.25 %. Pre-existing defects
logged in `deferred-items.md`, not fixed: a Phase 26 intra-doc link in `token_counter/mod.rs`, the
`cli_isolation` `--all-features` failure, `cargo doc -D warnings` red in `paladin-ai-core`.

**Phase 31 complete (2026-09-15)** — lossless-token-accounting, the keystone Token Economy phase
(ACCT-01…05, breaking under ADR-0051): `TokenUsage` gains `cache_read_tokens` / `cache_write_tokens` /
`reasoning_tokens` as `#[serde(default)]` optionals with an inclusive `total_tokens` contract, doc-tested
`with_*` builders and saturating `Add`/`AddAssign`/`Sum`; `from_total` is deleted outright; `PaladinResult`,
`NodeExecutionRecord`, `TraceEvent::NodeFinished`/`RunFinished`, Formation/Phalanx `per_paladin_tokens` and
the `TraceDispatcher` accumulator all carry the full split; `StreamingResponse`/`ChunkMetadata` are
`#[non_exhaustive]` with a terminal-chunk `usage` contract implemented by `CompatEngine`, OpenAI, DeepSeek,
Anthropic (cache-inclusive `prompt_tokens` correction) and Gemini, proven by a ninth shared conformance case
across eight adapters (the generic OpenAI-compatible server is the documented exception); JSON/Markdown/Table
heralds, the CLI, the `TokenUsageResponse` HTTP DTO, SSE payloads and the regenerated `openapi.json` expose
the breakdown; `MIGRATION.md` §9.2 gained seven empirically-derived allowlist-matched rows (13/13 set-equal),
`CHANGELOG.md` `[0.10.0]` records the carrier change and both corrected under-reports. 7 plans in 6 waves;
verification `passed` 5/5; code review CR-01 (agent streaming `done` event dropped usage) and WR-01 fixed;
coverage 90.30 %; `make test` 3678/0. Carried: 77 pre-existing `cargo doc` warnings (WINDOWS.md #36) and
the `cli_isolation` `--all-features` conflict (deferred-items.md) — neither introduced by this phase.

**Phase 30 complete (2026-09-14)** — token-economy-vocabulary-commissary-anchoring, the first of the
four Token Economy phases (VOCAB-01…07, docs only): the units-plain / roles-medieval vocabulary rule is
written into this file, `docs/src/architecture/domain-model.md` and `.github/copilot-instructions.md`;
`Commissary` is anchored by ADR-0049 (design, Quartermaster→Commissary rename rationale, nine rejected
names) and a new `docs/src/architecture/commissary.md` page in the mdBook nav; `Treasurer` is reserved
by ADR-0050 (0/0 in-tree as a code symbol, installs-not-replaces `TokenBudget`, Milestone 14, downstream
guardrail); ADR-0051 records the Phases 31-33 clean-break supersession of X-03; the four meanings of
`max_tokens` are one table in the configuration guide; `ExecutionMetadata.cost_estimate` rustdoc is
marked reserved at five sites with signatures untouched; `grep -rniE '\bQuartermaster\b' crates src`
returns nothing. 3 plans in 3 waves; verification `passed` 7/7; code review 0 critical / 1 advisory
warning (WR-01: the terminology table names `llm.anthropic.max_tokens`, which is not a settable YAML
key — only `ANTHROPIC_MAX_TOKENS` is read; open, fix via `/gsd-code-review 30 --fix`). Only two `.rs`
files changed, both comment-only; no migration-register or semver-allowlist rows.

**Phase 28 complete (2026-09-09)** — observability-tooling, the v0.10.0 milestone's seventh planned
phase (OBS-01…04): the authoritative `TraceRecord`/`TraceEvent` stream with a per-run gapless `seq`,
panic-isolated `CompositeSink` fan-out and a default-on structured-log sink; an `otel`-gated OTLP
exporter with span-per-attempt trees verified against an axum collector stub; persisted `run_traces`
(migration 006, three backends) feeding `RunStreamMode::Replay` on the one-producer SSE bus;
golden-tested `WarGraphDoc → Mermaid/DOT` exporters with an execution overlay reachable via
`paladin-cli graph export`/`run export` and an admin-gated `dev-ui` inspector page; and the new
`paladin-eval` composition crate (ADR-0048) running `.eval.yaml` scenarios through a `libtest-mimic`
harness and `paladin-cli eval run --repeat/--bless`, with E2E-1/2/3 dogfooded as eval scenarios.
17 plans in 8 waves; verification `passed` 4/4; UAT 2/2 human checkpoints; `28-SECURITY.md`
`verified` (75/75 threats closed); coverage 90.28 % on `ff78a6b5`; api-surface baseline regenerated
(3936 items). Known deviation: PRD 07 criterion 6's ≤3 % tracing-overhead bar measured at
+22.18 % (log sink) / +18.46 % (composite) on the synthetic all-Function-node bench — non-CI-gating by
D-37 and accepted by maintainer sign-off at close-out UAT (re-measured in Phase 45: +19.36 %/+16.19 %, 45-BENCH-EVIDENCE.md).

**Phase 27 complete (2026-09-08)** — platform-api, the v0.10.0 milestone's sixth planned phase: durable background runs (`Run` status machine, `RunRepositoryPort` SQLite/Postgres, `RunQueuePort` InMemory/Redis with Lua lease claims), a worker pool with lease heartbeats, resume-not-restart redelivery and cross-instance cancellation, Parley `AwaitingInput` release and same-`run_id` resume, live SSE streaming with a documented polling degraded mode, append-only versioned assistants with `WarGraphDoc` compile and a restart-stable fingerprint, cron schedules, HMAC-signed webhook delivery behind an SSRF guard, and the production-shaped HTTP surface (auth, rate limits, scopes, pagination, regenerated `openapi.json`, generated Python/TypeScript clients smoke-tested in CI). 26 plans (18 planned + 8 gap-closure), verification passed 6/6 after a gap-closure cycle whose live proof is `27-CI-EVIDENCE.md` (CI run 34245093476 @ `2bf43cd2`: `redis-queue` 19/19 live, `postgres-integration` 87/87 live, coverage 89.98 % ≥ 82 % floor, `sdk-clients` both generated clients reach `completed`, `api-surface` unchanged at 3763 items on CI's own nightly via the new `normalize-api-bounds.py` canonicaliser, new `e2e-platform-api` job 1/1). Code review of the gap-closure set: CR-01/WR-01…04 remediated; the second-pass advisories WR-27-01 (the `Ok(None)` signing-key arm in `webhook/service.rs`, fixed `4b6592de`) and IN-27-01 (stale eslint comment in `smoke.ts`, fixed `b5ee33d4`) are both closed in `27-REVIEW-FIX.md`. Security: `27-SECURITY.md` is `verified` with `threats_open: 0` — 107/107 threats closed at ASVS L1, the one blocking `high` (T-27-22-02, the WR-27-01 arm) re-audited closed on 2026-09-08 (`849acdb1`). Carried concerns: WINDOWS.md rows 31/32 track the deferred `Agent`-kind webhook/live-bus delivery and the unscoped run-read routes; webhook SSRF DNS rebinding remains a documented limitation.

**Phase 26 complete (2026-09-07)** — agent-runtime-enhancements, the v0.10.0 milestone's
fifth planned phase: the `ExecutionMiddleware` onion chain on `PaladinExecutionService` with
`AgentRuntimeConfig` (twelve inert-by-default sub-structs, `build_chain`), the limit / guardrail /
retry-fallback / history-trimmer / summarization / vault-recall built-ins and a `#[non_exhaustive]`
`StopReason`; the `LlmRequest` builder with native `response_format` across OpenAI / compat /
Gemini / DeepSeek; `GarrisonEntry.is_summary` with latest-summary-wins effective history; the Vault
(`VaultPort`, in-memory / SQLite / semantic adapters under one contract suite, embedded sqlx
migrations, `ConfinedVault` segment-wise namespace confinement in `paladin-ports`, `RunScope` /
`execute_scoped`, engine Vault grants on every `NodeContext`, `VaultTools` over `InProcessArsenal`);
first-class structured output (`StructuredExecutorPort` / `StructuredExecutorExt`, `output_schema`
on engine nodes with fail-closed validation and graph fingerprint `v6`); the shared LLM conformance
suite (24/24 cells measured, 0 adapter gaps); the tool-error policy (redact-then-bound
`format_result` / `format_error`, `PaladinError::ArmamentFailed`, FeedToModel / FailRun with per-tool
override) plus the opt-in prompt-level tool-call protocol; and the `reasoning_agent` preset. 21 plans,
verification passed 10/10 (re-verified after a code-review fix pass: CR-01, CR-02, WR-01, WR-03 fixed,
WR-02 documented, IN-01 open advisory), coverage 89.58 % (floor 82 %), semver 11/11 vs 0.9.0, MSRV
1.88, `.project/current-exports.txt` regenerated (3057 items — closes the Phase 25 api-surface
concern). Carried concerns: CI's "Check documentation" step fails on any rustdoc warning and the
workspace carries ~60 pre-existing ones unrelated to Phase 26 (Phase 26's own were removed);
Docker-gated tiers (Qdrant `SemanticVault`, live Ollama, Postgres/Redis) are CI/UAT-only.
`26-SECURITY.md` is `verified` with `threats_open: 0` (`eb9051a2`, 2026-09-07).

**Phase 25 complete (2026-09-06)** — node-level-fault-tolerance, the v0.10.0 milestone's
fourth planned phase: the Aegis policy bundle (a `Transience` taxonomy with table-driven
`transience()` on `PaladinError`/`LlmError`, structured `NodeError`, `BattalionError::Node`,
three enums `#[non_exhaustive]`), per-node retry with provable backoff (paused-clock sequence and
jitter bounds, `TransientOnly` predicate, fail-closed `EngineRegistries` for predicates and
handlers, per-task Muster retry with ordered `AttemptRecord` history and per-attempt trace
events), nested timeouts (`HeartbeatHandle`, per-attempt `run_timeout`/`idle_timeout` named by
`TimeoutKind`, an enforced `EngineLimits.run_timeout`), typed error handlers (`Route`/`Absorb`/
`Custom` dispatch after retries exhaust, worker-template restrictions, handler-raised Parley
through the HITL-01 path, `max_node_visits` bounding compensation cycles), the shared
`map_http_status` redact-then-bound helper across all nine provider adapters,
`FallbackLlmAdapter` (Transient/Unknown-only hops, the first-chunk streaming rule,
`PaladinResult.served_by` under option (b)/D-26 registered deliberate-breaking), and node result
caching (`NodeCachePort` with in-memory and `redis-cache` adapters under one contract suite,
`CachedDelta`, blake3 key composition, fail-closed cache validation) — persisted
Waypoint/Battlefield shapes unchanged, graph fingerprint bumped to `v5`, the mdBook
`fault-tolerance` guide, MIGRATION §9.1–§9.7 rows resolved. 14/14 plans over 9 waves;
verification passed 5/5 first time. Gate evidence on the final code commit (`462a1442`):
coverage 89.34 % (floor 82 %), `cargo semver-checks` 11/11 vs 0.9.0 with exactly the five
allowlisted lints, `make security` clean, MSRV 1.88 clean. Code review `25-REVIEW.md`: 2
critical (CR-01 the Anthropic usage-cap hint is read from the unredacted body; CR-02
openai/anthropic/deepseek clients still follow redirects with a credential header — pre-existing,
tracked in `deferred-items.md`), 3 warnings, 1 info — fixes outstanding
(`/gsd-code-review 25 --fix`). FT-01 … FT-06 complete. `25-SECURITY.md` not yet produced
(`/gsd-secure-phase 25` outstanding).

**Phase 24 complete (2026-09-05)** — pause-resume-history-graceful-shutdown, the v0.10.0
milestone's third planned phase: the Parley value types and the suspend-persist-resume spine (a
node, or a first-class `Gate` node with Battlefield templating, raising `ParleyRequest`s suspends
the run into one `AwaitingInput` Waypoint carrying every parley of the superstep, releases its
resources, and resumes from a different process), the `parley.` directive envelope for LLM-raised
parleys, `resume_with` total validation per response kind with typed errors that leave the thread
suspended plus `expires_at`/`on_expire`, Chronicle lineage (`fork_of`, `child_on_branch`,
`replay`/`fork`-with-edit through `ChronicleService` with the original chain byte-identical),
graceful shutdown (`ShutdownCoordinator` grace handling, over-grace nodes `Skipped` and re-listed
in the vanguard, SIGTERM/SIGINT drain wired in `paladin-server` with `k8s/` manifests and docs
updated — M-B-02), the `ParleyPort` seam with `GraphRegistry`/`WaypointStoreConfig`, thread
routes `GET /v1/threads/{id}/state`, `POST /v1/threads/{id}/resume`, `GET /v1/threads/{id}/history`
with `openapi.json` regenerated, the graph fingerprint bumped to `v4`, and the mdBook
`parley-and-chronicle` guide. 14/14 plans (12 executed + 2 gap closure); first verification
`gaps_found` 5/6 (post-CR-01 documentation drift), re-verification 6/6 after 24-13 aligned
CHANGELOG/MIGRATION §9.6/user guide to the admin-gated resume posture and 24-14 recorded the human
read of the CR-02 fix as `approved`. Code review CR-01 (any authenticated role could resume any
thread — now `require_admin` on resume, interim narrowing of D-24 pending PLAT-06) and CR-02
(`MusterProgress` lost on a shutdown-grace abort mid-Muster) plus WR-01…03 fixed in tree; the
post-fix re-review left 0 critical / 3 advisory warnings in `24-REVIEW.md` (in-memory
`list_threads` ordering, `TraceDispatcher` lock-poison `expect`, the accepted any-role read
routes). HITL-01 … HITL-05 complete. `24-SECURITY.md` not yet produced (`/gsd-secure-phase 24`
outstanding).

**Phase 23 complete (2026-09-04)** — control-flow-dynamic-routing-fan-out-subgraphs, the v0.10.0
milestone's second planned phase: BUG-01 fixed fail-closed on both `CampaignExecutionService` and
`WarEngine` (RED `b2d05045` → GREEN `8d5ef333`; an unregistered `EdgeCondition::Custom` now fails
graph validation before any node executes, through a registered async `EdgeConditionEvaluator` —
M-B-01, the program's sole sanctioned behavioral break, with its worked example in `MIGRATION.md`
§9.1), node-driven routing via `Directive`/`NextStep::{Edges, Goto, End, Muster, Parley}` with a
per-node `DirectiveParser` defaulting to `PlainOutput`, Muster map-reduce fan-out (runtime-N
workers in one superstep, `task_key`-ordered merge, payload isolation under the `muster.`
namespace, `max_muster_tasks` carried by the new `EngineConfig` at `src/config/engine.rs`,
mid-muster resume from intra-superstep progress Waypoints), `NodeSpec::Battalion` subgraph nesting
(`StateMap` mapping, injective child `ThreadId`s, `checkpoint_ns`, resume-mid-child, recursion
rejected at validation), LLM-evaluated routing (`LlmDecisionEvaluator` and Commander
`StrategySelection::Semantic`, off by default, falling back to Heuristic with the cause recorded),
and the graph fingerprint bumped `v2` → `v3`. 12/12 plans; verification 5/5; UAT 80/80 — 76
deliverables covered by their own passing tests, 4 human sign-offs including the Postgres Tier-2
contract suite proven on CI run 33901818056 (the devcontainer has no Docker). CF-01 … CF-05
complete. Code review's CR-01 (empty-Vanguard panic at the recursion limit) and WR-01/WR-02 fixed
in tree; security register verified with 0 open threats.

**Phase 22.1 complete (2026-09-03)** — engine-readiness-defect-and-msrv-follow-up, the inserted
follow-up that closed Phase 22's residuals plus one defect found while discussing it: BUG-03
(cycle-bootstrap starvation — a starvation-release tier in `compute_next_vanguard`, a validate-time
guard and a run-end truthful-outcome check, test-first), the MSRV floor raised to a measured 1.88
(one `workspace.package.rust-version`, all crates inheriting, `resolver = "3"`, the 22-17 lockfile
pin-backs reverted so RUSTSEC-2026-0009 cleared without an exception), CR-01 (the fingerprint now
hashes entry set, defer flags, dynamic targets, dispatch rules and output fields with serde-canonical
bytes, pinned by a golden test), BUG-04 (resume now restores a `FrontierSnapshot` persisted on the
Waypoint instead of rebuilding the Frontier from scratch — promoted into scope by developer decision
at the 22.1-05 checkpoint), and G-22-1's closing evidence as whole-run-success CI runs 33706948313
and 33758221386 (declared 26 → 28 Postgres contract tests). 7/7 plans, verification 18/18. Advisory
code review left one pre-release fingerprint-encoding finding (delimiter collisions) and two warnings
in `22.1-REVIEW.md` for a follow-up.

**Phase 22 complete (2026-09-02)** — battlefield-state-superstep-engine, the v0.10.0 milestone's
first phase: typed Battlefield state, the superstep WarEngine with checkpoint/resume over three
WaypointPort backends (the Postgres Tier 2 contract suite now provably executes in CI — run
33688238662), eligible-set reachability validation (BUG-02 closed), and crash-safe retention on
the prune_thread primitive. 17/17 plans, all three UAT gaps closed. Residuals routed to inserted
Phase 22.1: the frontier readiness defect, the MSRV-1.85 vs rmcp-pinned process-wrap decision,
and CR-01 (fingerprint omits defer_flags).

**Shipped: v0.9.0 "Security Tooling" (2026-09-01)** — Phases 18-21, 25 plans, 20/20 requirements
(SAST-01…04, PUB-01…05, PUBOPS-01…05, ARTIFACT-01…06). Audit status `tech_debt`, no blockers:
`.planning/milestones/v0.9.0-MILESTONE-AUDIT.md`.

**Released for real on 2026-09-01, hours after the close** (superseding the close-time "no tag
was cut" note): at the user's direction, release numbers were reconciled with milestone names.
PR #50 bumped all twelve manifests `0.8.1-rc.5` → `0.9.0` and curated the changelog; tag
`v0.9.0` was cut on merge commit `0b5d4106`; release run `33542459191` completed fully green —
**all eleven crates published to crates.io at `0.9.0`** via Trusted Publishing
(registry-verified), with a stable GitHub release carrying four binary archives, per-asset
checksums, `SHA256SUMS`, the SBOM, and a digest-pinned image reference. **First stable release
since 0.5.1 (2026-06-04)** — 0.6.0, 0.7.0 and 0.8.0 were finalized in the changelog but never
released, and the 0.8.1-rc line never graduates. From v0.9.0 forward, release versions track
milestone names.

What v0.9.0 settled, in one paragraph each:

- **The Rust-SAST question is answered by measurement, not adoption.** CodeQL provably analyses
  all 385 first-party `.rs` files — the exact coverage proof whose absence disqualified Snyk —
  and was then itself disqualified as a required-check-grade Rust SAST (version-scoped: CodeQL
  `2.26.3` / `rust-queries` `0.1.40`; SQL injection, path traversal and regex injection never
  fired across four independent measurements). `codeql.yml` is retained advisory-only behind a
  governed dismissal register, and the manual credential-handling review remains the primary
  control, stated plainly everywhere the gap was previously recorded.
- **Publishing runs on ephemeral OIDC credentials.** All eleven crates publish through
  per-run tokens minted under the protected `crates-io` environment; the long-lived "Paladin"
  token is revoked at the registry (operator-confirmed) and the `CARGO_REGISTRY_TOKEN` secret is
  deleted — proven in ratchet order by a real `0.8.1-rc.2` publish before anything was revoked.
- **A release is now gated, idempotent, and recoverable.** A pre-publish consistency gate (tag ↔
  eleven manifests ↔ eleven changelogs ↔ recorded CI conclusion) structurally blocks
  `cargo publish`; a same-tag re-run is the supported recovery and reaches the publish step;
  already-published is read from registry state; a run that moves nothing fails; and the
  stuck-halfway runbook with its yank policy was rehearsed live (v0.8.1-rc.3/rc.4).
- **A release hands a consumer something real.** Curated `CHANGELOG.md` body (missing section
  fails the run), binaries that actually build under their required features, an image pinned by
  immutable digest, aggregated `SHA256SUMS` with one-command verification, SBOM scope stated —
  proven end-to-end on `v0.8.1-rc.5`, the first fully-green release run in this project's
  history, with every declared human check closed by recorded UAT.

## Current Milestone: v0.12.0 Hardening, Provider Completion and Local Embeddings

**Goal:** Clear everything v0.11.1 deferred (the Phase 58 re-home register, the dependency security
upgrades, the maintainer-only items), then finish the provider work and land the offline embedding
adapter, shipping as `v0.12.0`. Started 2026-12-02; new phases start at **Phase 59**.

**Target features:**
- **Security upgrade** (`todos/pending/2026-11-18-security-advisory-upgrade.md`): `rmcp` 2.1.0 to
  >= 3.9.0 first (RUSTSEC-2026-0462 is a live exposure with only a partial control), `sqlx` 0.8 to
  0.9.1 (`libsqlite3-sys` >= 0.39.0), `utoipa` 5 to 6 with `utoipa-swagger-ui` 9 to 10 (lifts `zip`
  to 9.x and retires the four standing `zip 3.0.0` exceptions), a recorded `chrono` / `chrono-tz`
  disposition, the OSV-Scanner alerts 23-25, and every interim exception row added 2026-11-20
  deleted by the step that makes it obsolete; `make security` green on no interim exceptions.
- **Correctness defects:** the worker `nack`-and-redeliver outcome loss (57 CR-01), the
  `AdmissionSettlement::drop` refund of a run that then commits (57 IN-03), the fence-marker TTL cap
  (57 IN-05), the two `cancel_tests` timing races, the treasury-spend flake (F-58-03), and FIXES-04
  (`RunStatusValue::Cancelled`).
- **The rest of the Phase 58 re-home register** (33 todos addressed to `v0.12.0 Phase 1`):
  credential and config hygiene (News API key in the URL, the Treasurer webhook-secret placeholder
  and empty-env wipe, worker pods mounting admin keys, unsanitised `s3_error_code`), gate-script
  false passes (findings-log, migration-allowlist, crate-wide-allow mirror, release-body `set -e`),
  the semver baseline re-pin to `0.11.1`, the base-layer retirement, the `gpt-4` model-id sweep and
  registry-membership check, and the docs and first-run fixes including the `#[ignore]` inventory.
- **Provider completion:** PROV-05 OpenAI Responses API for the pro tier; z.ai as a full provider
  (`llm.zai` config block, the deliberate `LlmConfig` semver break that makes this release 0.12.0,
  swap matrix, live smoke evidence, seeded registry); the reasoning-budget hint for reasoning models.
- **Local embedding adapter:** incorporate PR #68 (`feature/local-embeddings`, from the Web3
  Security Paladin agent): `LocalEmbeddingAdapter` in `paladin-llm` behind the off-by-default
  `local-embeddings` facade feature, BAAI/bge-small-en-v1.5 through ONNX Runtime (`fastembed` 7.1.0,
  `ort` 2.0.0-rc.13, load-dynamic), operator-supplied model paths with size and sha256 checks, no
  run-time download. The PR was cut from `70657919` (v0.11.0), so it is rebased onto `main`, taken
  through `make api-surface` (never run on the PR) and `make security`.
- **Maintainer items:** Codecov upload (R-72), the bare-host coverage walk, the v0.10.0 section-11
  sign-off boxes (R-73, a human tick), the stale `.planning/HANDOFF.json`.
- **Release:** `v0.12.0` on crates.io through Trusted Publishing.

## Previous Milestone: v0.11.1 Dogfood Cleanup (shipped 2026-11-06, closed 2026-11-07)

<details>
<summary>Scope, decisions at open and scope guards as they stood — preserved verbatim; the shipped record is in <code>MILESTONES.md</code> and <code>milestones/v0.11.1-*</code></summary>

**Goal:** Close the security, correctness, release-process and first-run gaps v0.11.0 left behind,
plus whatever dogfooding v0.11.0 (the maintainer's own runs and the web3sec consumer's return against
the `v0.11.0` tag) surfaces, so the `v0.11.1` tag ships with `WINDOWS.md` `open_count: 0` and a
milestone audit that reads `passed` rather than `tech_debt`.

**Target features:**
- Release-process and CI repair — semver baseline re-pinned to 0.11.0 with `paladin-eval` added,
  the crate-wide semver allows dropped, `check-migration-allowlist` wired into `ci.yml`, the
  `main`-only E2E and publish-dry-run jobs run on PRs, the release-body builder's 131,072-byte argv
  cap fixed (`jq --rawfile`), advisory CodeQL alerts triaged, issue #41 closed (inventory D1–D7).
- Tenant isolation closure — one visibility gate for `/v1/threads/*`, run submission and fork;
  the service-layer tenant check on cancel; error-body redaction on the run controller; the
  principal/tenant check on `GET /agents/{id}/jobs/{job_id}`; a boot-time assertion that a
  configured Treasurer is actually attached to the worker pool (A1–A5, A8 — the only S1 cluster).
- First-run usability — unexpanded `${VAR}` HTTP auth keys refused at boot with a named error and
  the examples made honest; README/docs/k8s version strings corrected and held by a
  `check-version-strings` gate; crate changelog corrections in the 0.11.1 entries; stale doc, count
  and link nits; the committed API-surface snapshot refreshed (B1/C1–C8, C10).
- Correctness small fixes — the `todo!()` panic in `paladin-content` fenced, Failed-vs-Halted
  mapping on the agent-kind run, `RunStatusValue::Cancelled` in `paladin-eval`, the `claude-opus-4-8`
  seed row, hermetic `run_api_wiring` tests, the non-flaky cancel test, lint and stub leftovers
  (B2–B6, E1–E5, E7).
- Dogfood findings — one or more phases scoped from `.project/v0.11.1/02-dogfood-findings-log.md`
  once the maintainer's runs and the web3sec return (`47-HANDOFF-web3sec.md` §6) are in; every
  `DF-nn` entry dispositioned (in / out with a reason / duplicate) before the tag.
- Register hygiene close-out — `/gsd-validate-phase` on the nine draft phases, SUMMARY frontmatter
  repaired, WINDOWS rows 56/68/69/79 dispositioned, the three diagnosed debug sessions archived,
  a bounded human read of the Phase 40 judgment-tier prohibitions (F1–F5).

**Input of record:** `.project/v0.11.1/` (`00-README.md`, `01-carried-gaps-inventory.md`,
`02-dogfood-findings-log.md`, `03-suggestions-and-scoping.md`), snapshot 2026-10-27 on `main` at
`ebf04f1`. Inventory row ids (A1…G4) and finding ids (DF-nn) are the cross-reference keys. New
phases start at **Phase 52**.

**Decisions taken at milestone open (2026-10-27):**
- OpenAI Responses API for the pro tier (G2) — **out**; stays the pending todo and becomes the first
  item of the next feature milestone. v0.11.1 carries no feature item.
- `${VAR}` in HTTP auth keys (B1) — **refuse at boot** with a named error naming the key; fix
  `config.example.yml` and the `k8s/server/configmap.yaml` header. No new expansion path.
- Research — skipped; the carried-gaps inventory is the research for a cleanup milestone.
- Smaller decisions, as the outline recommends: A6 reserved tenant/key literals rejected (cheap
  validation); A7 unattributed pre-Phase-41 schedules get a boot-time `warn!`, no backfill; B4
  unpriced reachable models get a boot/admission warning, workflow assistants are not refused; B9
  Grok vendor cost fields stay deferred; B10 "the server attaches no node cache" is documented, not
  wired; B12 cache-key version kept and documented; D5 the publish-order reading is recorded as
  accepted; D10 the eight crate-level `#![allow(rustdoc::…)]` are removed but the all-features CI
  test job stays out; F5 a bounded human read of the Phase 40 subset only; G3 the base-layer
  content/data items are reviewed and fenced, not finished.
- Versioning — a patch bump under semver 0.x. If a security fix in the tenant-isolation theme forces
  a persisted or public-surface break, the number becomes `v0.12.0`, decided when the break is
  known, not at the tag.

**Scope guards:** no new ports, adapters or HTTP routes except where a security fix needs one (a
tenant column on threads is a migration, not a feature); no `MIGRATION.md` break unless forced by a
security fix; stubs that panic are fenced with an `Err`, never finished; accepted contracts
(inventory §H — ADR-0057 check-only boundary, streamed-call overshoot, agent-loop no-Waypoint, the
OBS-05 waiver, the aggregate spend route, the FUT register) stay out; measurement work (Ollama /
OpenAI-compatible probes, quota-body capture, retry-counter unification — C9) stays out unless a
dogfood run on that provider hands over a captured body.

</details>

## Previous Milestone: v0.11.0 Treasurer Spend Governance (shipped 2026-10-27)

<details>
<summary>Scope, extensions and locked positions as they stood at close — preserved verbatim; the shipped record is in <code>MILESTONES.md</code> and <code>milestones/v0.11.0-*</code></summary>

**Goal:** Give Paladin an output-side Treasurer that prices token usage in currency, keeps a durable
spend ledger, enforces rolling per-tenant and per-API-key allowances, and paces requests against
provider rate limits. Alongside it, close the debt v0.10.0 carried forward and ship v0.11.0 to
crates.io.

**Source of truth:** `.project/Milestone_14-Treasurer/` (overview + Epic 1 PRD
`prd-treasurer-spend-governance.md`, R1-R6). Its "v0.12.0+" version target reflected sequencing
behind Milestone 13, whose hard prerequisite (lossless `TokenUsage`, ACCT-01...05) shipped in v0.10.0
Phases 30-33. The PRD's open operator question is answered: **full governance** (operator-confirmed
2026-09-24).

**Target features:**
- **Pricing and cost (FUT-08, R1/R2):** an operator-configured per-model price table (prompt /
  completion / cache / reasoning; nothing bundled), and `ExecutionMetadata.cost_estimate` populated
  end-to-end. It stays `None` for a model with no configured price.
- **Treasurer and allowances (R3):** a `Treasurer` service and a new `allowance` config key per
  tenant and per API key. Allowances reset over rolling periods, with an optional lifetime cap. A
  draw is refused at admission when the allowance is already exhausted, and a run in flight halts
  cleanly (typed error, checkpoint kept, resumable) when a draw would overspend. The Treasurer
  installs the per-run `TokenBudget` rather than replacing it.
- **Spend ledger (R5):** a new ledger port with in-memory, SQLite and Postgres adapters (the
  `RunRepositoryPort` pattern). Spend shows up in heralds, the CLI and traces.
- **Rate pacing (FUT-09, R4):** in-process back-off on 429 / `Retry-After`, pacing shared across
  workers through Redis, and a distributed cache-stampede lock.
- **Legacy API clean break:** remove Battalion `RetryPolicy` / `ErrorStrategy` / `NodeError`, the
  legacy Formation/Phalanx/Campaign timeout handling, and `PaladinError::LlmError(String)`. This
  needs a recorded X-03 supersession, `MIGRATION.md` §9.2 rows and `cargo semver-checks` allowlist
  entries.
- **Base entity rename (added 2026-10-12, Phase 48):** the pre-engine base-layer wrapper
  `paladin_core::base::entity::node::Node<T>` becomes `Entity<T>` (payload field `node` → `data`),
  as a clean break under a Phase-48-only X-03 supersession (the Phase 31-33 / 44 pattern) unless
  the owner opts for a one-release deprecated alias, with a serde alias so persisted JSON still
  loads; the
  unused base-layer items (`Field`, `Collection`, `Element`, two versioning services) are removed
  or kept with a reason; "node" is reserved for the graph sense (`NodeId`, `NodeSpec`,
  `StateNode`, …), which is untouched. Runs after Phase 44 and before Phases 46-47 because it is a
  public-API break the v0.11 migration guide and tag must carry.
- **Downstream adoption (added 2026-10-14, Phase 49):** Paladin's only consumer, Web3 Security
  Paladin, moves from its pre-`v0.10.0` submodule pin onto the `v0.10.1` tag in one coordinated
  step (Milestone 13 §5: clean break, no shims, coordinated pointer bump); Paladin gains a
  compile-only consumer-surface muster over the imported surface and a `MIGRATION.md` consumer
  note, so the next downstream break — already four items on this tree: `ErrorStrategy`, the
  legacy `NodeError`, `Node<T>` → `Entity<T>`, `PaladinResult.cost` — is red upstream first. The
  first of a series of consumer-driven phases that run before Phases 46-47.
- **Provider parity (added 2026-10-14, Phase 50):** any agent can be moved between the nine LLM
  providers by changing configuration only, or the build fails early naming the provider, model
  and parameter. Fixes the OpenAI adapter's empty user message on the execution-service path,
  models parameter support per provider *and* per model (an ADR amending 0004), adds
  config-driven provider construction as a library API with all nine adapter/config pairs on the
  facade, a dated per-model profile registry that Commissary rations against, response/error
  parity across the adapters (empty output, typed refusal, usage cap, cache-write, reasoning
  text, stop sequences), per-step models in fallback chains, and all nine adapters in the
  conformance suite and live smoke. The second consumer-driven phase before Phases 46-47; the
  companion reasoning-effort handoff is the next.
- **Adjustable reasoning effort (added 2026-10-14, Phase 51):** one provider-neutral
  `ReasoningEffort` setting per request, per agent and per provider that every adapter translates
  exactly to its vendor's native wire form or refuses loudly before the HTTP call
  (`LlmError::UnsupportedParameter`), built around the measured silent-no-op hazard (Kimi ignores a
  top-level `reasoning_effort` with HTTP 200; an unconfigured `kimi-k3` reasons at `max` and returns
  nothing). Supported levels come from Phase 50's model-profile registry; requested and effective
  effort are surfaced on the response and trace stream; `Budget(n)` is validated against vendor
  bounds and `max_tokens`; an ADR amending 0004 and an mdBook "Reasoning effort" page close it. The
  third consumer-driven phase before Phases 46-47; the handoff read `v0.10.1`, the feature ships in
  v0.11.0. **Sealed 2026-10-23:** 20/20 plans (14 planned plus six gap-closure plans 51-15..20),
  verification `passed` 7/7, UAT 3/3 (CI coverage 92.73 % lines against the 82 % floor; Anthropic
  `Budget(n)` accepted as operator-override-only; Gemini 2.5 ids accepted as `Unmeasured`), security
  61/61 closed (ADR-0062).
- **Consumer-surface readiness (inserted 2026-10-19, Phase 50.1, after Phase 50 and before
  Phase 51):** the six gaps web3sec's pre-measured v0.11.0 bump found (fourth handoff, 2026-10-18)
  are closed before the tag: the Aegis family is nameable through the `paladin` facade so the
  MIGRATION §9.8 Battalion recipes need no `paladin-ai-core` dependency; the nine `*Config` types
  share one `new(..)` shape with `with_timeout_seconds` / `with_base_url` on the shared knob
  builders (the 2026-10-16 harmonisation todo, resolved as a registered clean break by owner
  decision 2026-10-18, so Phase 51 extends a settled shape); the consumer-surface muster pins what
  the consumer actually uses, proven red first; §9.8 names the pre-`v0.10.0` rows, the lost
  in-adapter 429 retry with the Cadence recipe, decorator `model_profile` forwarding and the
  adapter-wide context-window consequence; a pacing-only composition path reaches the facade; and
  the consumer's two production models are seeded within the seed rule (D-E). Rides the single
  consumer bump; web3sec adapts once 50.1 seals and reports back before Phase 46 freezes the guide.
- **RustFS (FUT-10):** replace the terminal quay.io MinIO pin in the dev/test stack, CI and the
  Kubernetes smoke test.
- **Platform deviations:** scope `GET /runs*` per caller (`WINDOWS.md` row 32); SSE and webhook
  emission for legacy `Runnable::Agent` runs (row 31); SSE `done` reports `Cancelled`, not
  `halted`, for a caller-cancelled run (D-14).
- **Tracing overhead (D-16, row 35):** optimise `TraceDispatcher::emit` / `LogTraceSink`
  serialisation toward PRD 07's ≤ 3 % bar.
- **Docs currency:** the audit-owned fixes (eleven → twelve publishable crates, the `paladin-eval`
  Trusted Publishing and Credential History rows, the CHANGELOG `[0.10.0]` heading date), plus the
  Treasurer mdBook page, configuration docs and MIGRATION entries (R6).
- **Hygiene and release:** Nyquist validation for Phases 22, 24, 29, 30, 34, 36 and 36.1 (`draft`)
  plus Phase 28; the three roadmap-level v2 debt lines; a closing crates.io v0.11.0 release phase.

**Key context:** new phases start at **Phase 38**. `Treasurer` stays a framework-only word and must
never mix with the downstream `GarrisonTreasury` fixture term. The two-officer model (ADR-0049,
ADR-0050) holds: the Commissary is untouched, and `TokenBudget`, `TokenCounterPort`, `TokenUsage`
and `max_tokens` are not renamed. The existing rules still apply: MSRV 1.88, the 82 % coverage
floor (ADR-0006), and tags cut on `main` merge commits (the Phase 29 two-SHA rule).

</details>

## Previous Milestone: v0.10.0 Durable Agent Execution Runtime (shipped 2026-09-23)

<details>
<summary>Scope, extensions and locked positions as they stood at close — preserved verbatim; the shipped record is in <code>MILESTONES.md</code> and <code>milestones/v0.10.0-*</code></summary>


**Goal:** Evolve Paladin from a pattern-oriented orchestration framework into a durable agent
execution runtime — typed shared state, automatic per-superstep checkpointing with crash-resume,
human-in-the-loop pause/resume, dynamic control flow, per-node fault tolerance, a background-run
platform API, and standardized trace observability.

**Source of truth:** the approved design corpus in `.project/v0.10.0/` — program overview (00),
seven epic PRDs (01-07, epic prefixes `ENG`, `CF`, `HITL`, `FT`, `RT`, `PLAT`, `OBS`), and a
gap-analysis traceability matrix (08). The PRDs carry FR-level behavior (~135 FRs) and remain the
behavior source of truth; `.planning/REQUIREMENTS.md` scopes them as capability clusters with
explicit FR-range traceability. Cross-cutting rules X-01…X-11 (hexagonal boundaries, TDD with the
82% coverage floor, X-03 backward compatibility, X-10 semver hygiene via `cargo semver-checks`,
X-11 MSRV 1.85 discipline) apply to every epic, and a root-level `MIGRATION.md` (overview §9) is
a program-level living deliverable created in the first epic.

**Implementation order (overview §2):** 01 → 02 → 03 ∥ 04 → 05 (parallelizable with 03/04)
→ 06 → 07, with standalone items schedulable earlier. New phases start at Phase 22.

**Target features:**
- Battlefield typed state + superstep engine: cycles with bounded iteration, deterministic merge,
  automatic Waypoint checkpointing, resume with zero re-execution (Doc 01, keystone)
- Dynamic control flow: BUG-01 fail-closed fix, Directive node-driven routing, Muster fan-out,
  subgraph composition, LLM-evaluated routing (Doc 02)
- Parley pause/resume, Chronicle history/replay/fork, graceful shutdown (Doc 03)
- Aegis per-node fault tolerance: transience taxonomy, retry/timeout/typed error handlers, model
  fallback, node caching (Doc 04)
- Agent runtime: execution middleware chain, context-window management, Vault long-term memory,
  structured output, provider-conformance close-out (Doc 05)
- Platform API: background runs on a durable queue, threads over HTTP, versioned assistants,
  cron schedules, signed webhooks with SSRF guard (Doc 06)
- Observability: TraceSink event stream, OTel export, graph/execution visualization,
  `paladin-eval` harness (Doc 07)
- Program gates: `MIGRATION.md` complete per §9, semver + MSRV CI jobs, three E2E acceptance
  scenarios (crash-resume, approval gate, dynamic map-reduce), v0.10.0 release readiness

**Known PRD-vs-tree conflict (precedence: shipped tree outranks PRD):** PRD 05 §1/§2.5 assumes
provider coverage is "OpenAI/Anthropic/DeepSeek only" and specifies an OpenAI-compatible generic
adapter (RT-FR-20), a Gemini adapter (RT-FR-21) and an Ollama recipe (RT-FR-22) as new work — all
three shipped in v0.8.0 (PROV-01…04; `crates/paladin-llm/src/{openai_compatible,gemini,ollama}`,
facade features `llm-openai-compatible`/`llm-gemini`/`llm-ollama` live at `Cargo.toml:307-309`).
RT-06 scopes these as verify-against-the-PRD's-conformance-bar and close gaps (shared conformance
suite, FT-FR-01 transience mapping, documented Ollama recipe), not as greenfield builds.

**Extended 2026-09-14 — Token Economy (Phases 30-33), still v0.10.0.** Phases 22-29 closed
2026-09-10 with `0.10.0` bumped on the feature branch and no tag cut (Phase 29 D-18/D-21). Before
tagging, the milestone is extended with four phases sourced from the handoff corpus in
`.project/Milestone_13-Token-Economy/` (overview + Epics 1-4; authored from the downstream Web3
Security Paladin repo's token-economy systems analysis, findings F1-F8 / decisions D-1…D-9):

- Phase 30 — vocabulary rule (units/ports plain, roles medieval), `Commissary` anchored (ADR +
  mdBook), `Treasurer` reserved (ADR + downstream guardrail), `max_tokens` disambiguated,
  `Quartermaster` orphans purged, and the clean-break versioning decision recorded as an ADR
  (`VOCAB-01…07`, docs only) — **complete 2026-09-14**: ADR-0049/0050/0051 landed, verification 7/7
- Phase 31 — lossless token accounting: full `TokenUsage` (plus optional cache/reasoning fields)
  carried from the LLM port to `RunFinished` and a herald; streaming parity (`ACCT-01…05`,
  keystone, breaking) — **complete 2026-09-15**: seven MIGRATION §9.2 rows + allowlist entries, verification 5/5, CR-01/WR-01 fixed
- Phase 32 — one counting contract (`TokenCounterPort::is_exact`, `Commissary::new` without
  `is_exact_counter`, legacy `TokenCounter`/`TokenCounterFactory` retired) and one shared window
  resolver with a strict mode (`PRIM-01…05`, breaking) — **complete 2026-09-16**: `paladin_llm::window`,
  legacy pair removed, two §9.2 rows + allowlist entries, verification 5/5, review WR-01/IN-01 advisory
- Phase 33 — RAG rations through `Commissary::dispense` with shed records and a truncation
  marker; Phase 29's release gates re-sealed on the final commit (`COMM-01…04`, one clean break) —
  **complete 2026-09-16**: `RagRetrievalResult`/`RagRetrievalError`, `paladin-memory` → `paladin-llm` edge,
  proptest + ungated integration test, two N/A §9.2 rows, gates re-sealed on `69500c9b`, verification 25/25,
  review 3 warnings advisory
- Phase 34 — documentation currency audit: one read-only inventory of the mdBook, rustdoc and
  examples against the Phase 22-33 shipped surface, partitioned into the Phase 35/36 work lists
  (`CURR-01…05`, `.planning/`-only) — **complete 2026-09-17**: `34-AUDIT.md` 94 mdBook rows
  (38/55/1), 143 rustdoc rows (73→65 warnings + 77 all-features errors, not 14), 122 example rows
  (60/60 build), 60 + 207 work-list items, 5 deferred entries, SC5 proven by git diff, verification 5/5
- Phase 35 — mdBook currency: every one of the 60 `MB-nn` rows in `34-AUDIT.md` §5 closed by
  page edit, archive banner or new page (`CURR-06…10`) — **complete 2026-09-17**: the WarEngine
  superstep-engine guide written with a compile-verified `doc-examples` module, six new modules
  in all, the CLI appendix rebuilt from live `--help`, five appendix pages archived under ADR-0047
  banners, the ADR index page added, `docs.yml` gate + `make test` green, D-21 exit greps empty,
  `CHANGELOG.md` `[0.10.0]` `### Documentation` entry, `35-EVIDENCE.md` closure table; verification
  9/9 after the code-review fix loop repaired the engine example's discarded `EngineLimits`
- Phase 36 — rustdoc zero-warning bar and examples currency: every one of the 143 `RD-nn` and 64
  `EX-nn` rows in `34-AUDIT.md` §6 closed by ID (`CURR-11…15`) — **complete 2026-09-18**: both
  ADR-0033 bars green (`cargo doc --workspace --no-deps` 65→0 warnings; `-D warnings --all-features`
  exit 101→0) with no visibility widened and no new lint suppression, 14 new offline example
  programs (59 gap capabilities), router parity restored in both HTTP-host examples, the gallery
  index at 62/62 sections, `make doc-check` wired into `clean-code`, pre-push and the CI lint job,
  `check-all-examples.sh` mirroring the 8-target CI split, CI run 35290763563 green on every gate,
  `WINDOWS.md` #36/#37 fixed; surfaced two findings left open by design — #38 (`FailRun` builds
  `ArmamentFailed.reason` unredacted) and 309 diagnostics hidden behind eight pre-existing
  crate-level `#![allow(rustdoc::…)]` attributes (`36-…/deferred-items.md`, Phase 36.1); code
  review 1 critical triaged no-fix + 3 warnings fixed; verification 5/5

**Locked by the corpus overview §0 (operator-confirmed 2026-09-14):** the two-officer model —
`Commissary` (input-side, per-call window rationing; keep, do not rename) and `Treasurer`
(output-side, cross-run spend governance; reserve now, build in Milestone 14,
`.project/Milestone_14-Treasurer/`, not this cycle). `TokenBudget`, `TokenCounterPort`,
`TokenUsage`, `max_tokens` are not renamed; `Paymaster` rejected; `Quartermaster` stays retired.

**X-03 supersession (recorded per Roadmap Extension Protocol item 4):** the corpus rule X-03
("deprecations allowed, removals are not, before v0.11.0") is superseded for Phases 31-33 only by
the overview's clean-break policy (§5.1) — pre-1.0, one coordinated downstream consumer that pins
its submodule pointer and adopts the whole milestone at once. Every break still gets a
`MIGRATION.md` §9.2 row and a semver-checks allowlist row as refactor documentation, never as a
shim. Recorded as ADR-0051 (`.planning/decisions/0051-token-economy-versioning-x03-supersession.md`, Phase 30
VOCAB-07, 2026-09-14) and linked from Key Decisions.

Carried-in open items (unchanged from the v0.9.0 close; tracked, not this milestone's scope
unless a phase adopts them):

- The user-owned local coverage-reproduction walkthrough (STATE.md *Deferred Items*, unchanged
  since the v0.8.0 close).
- Nyquist validation unreconciled for all archived phases 05-21 (`/gsd-validate-phase <N>`).
- The five v0.9.0 debt items inventoried in `milestones/v0.9.0-MILESTONE-AUDIT.md`: the CodeQL
  re-probe trigger condition, the untested `workflow_dispatch` publish path, two pre-existing
  Phase 20 review findings (`workflow_dispatch` triggering, `make publish-dry-run`), and the dead
  `upload_url` output in `scripts/create-or-reuse-release.sh`.

</details>

## Requirements

### Validated

**Dogfood Cleanup — shipped v0.11.1 (tag 2026-11-06), closed 2026-11-07; crates at `0.11.1`**
(Phases 52-58, 84 plans, 52/53 requirements verified, FIXES-04 re-homed). Archive:
`.planning/milestones/v0.11.1-ROADMAP.md`. Requirements:
`.planning/milestones/v0.11.1-REQUIREMENTS.md`. Audit: `.planning/milestones/v0.11.1-MILESTONE-AUDIT.md`
(`passed`, 0 gaps). Phase records: `.planning/milestones/v0.11.1-phases/`.

- ✓ Release-process and CI repair — semver gate re-pinned to the published `0.11.0` baseline at
  `--release-type patch` through a tested `scripts/check-semver.sh` (12/12 crates incl. `paladin-eval`,
  223 checks pass, zero-check tripwire, red proven on a scratch-branch leaf break, `Semver Checks
  (vs v0.11.0)` required in the live ruleset); all six crate-wide semver allow tables removed and
  `MIGRATION.md` §11 opened; `check-migration-allowlist` in the required cargo-deny job; Publish Dry
  Run on every PR and End-to-End Tests under the `release` label; release body via `jq --rawfile`
  with a shared size-fit helper (limit 125,000, reserve 5,000) proven on a 243,044-byte body; 37
  CodeQL alerts registered in `CODEQL-DISMISSALS.md` and dismissed on the platform; issue #41 closed
  (CIREL-01 … CIREL-07, CIREL-09; D1–D7) — Phase 52, verified 2026-10-30. CIREL-08 (the eight
  `#![allow(rustdoc::…)]`) stays with Phase 55.
- ✓ Tenant isolation closure — one visibility gate (`load_visible_thread`, `permits_thread`: a
  thread belongs to the tenant of its latest run) on every `/v1/threads/*` route, held by an
  OpenAPI-derived route matrix; `GET /v1/threads` a bounded owner-filtered walk; submit and fork
  refuse a foreign thread with the missing-thread 404; `RunSubmissionService::cancel` tenant-checked
  at the service layer; agent job reads scoped by agent id and tenant; unreadable rows hidden from a
  tenant and redacted for an Admin; boot refuses a configured Treasurer without the engine-factory
  path, rejects reserved tenant/key literals and warns once on `NULL created_by` schedules
  (TENANT-03 … TENANT-10; A1–A5, A8) — Phase 53, verified 2026-10-31, ADR-0063; WINDOWS row 58
  closed. Review warnings WR-01…03 (thread-list 500 on a newer-schema row, owner lockout from a
  corrupt older row or a latest-run ownership transfer) carried as WINDOWS rows 85-87.
- ✓ First-run usability — any `http.auth.api_keys[].key` containing `${` is refused at config
  load with a message naming the entry (never the value), in every auth state and before the
  listener binds; `config.example.yml` ships zero loadable keys; the k8s server config is the
  `config.yml` key of `paladin-server-secrets` (`items` projection, `defaultMode 0440`,
  `fsGroup 65532`), `configmap.yaml` retired; every README/docs/`k8s/` install pin, `Current
  version` line, label and image tag reads the workspace version, held by `check-version-strings.sh`
  in `make check-gates` and CI (four pattern classes, one exempt file, fails on an empty scan or
  an unmatched class, observed red on a planted stale pin); memory/content changelog corrections
  under `[Unreleased]`, ADR-0056 citing ADR-0057, count-free release comments, dangling
  `[Unreleased]` link deleted, node-cache guide stating the server attaches no cache; FIRST-08
  reconciled under D-18 (the two symbols live in `paladin-ports`, guarded by `make check-semver`)
  (FIRST-01 … FIRST-09; B1, C1–C8, C10) — Phase 54, verified 2026-11-01, no new ADR. Residuals: the
  provider-key `REPLACE_ME` placeholder accepted (AR-54-03); `make release` runs no version gate
  before the tag (CR-01, carried to Phase 58).
- ✓ Correctness fixes, test hygiene and lint bar — no `todo!()`/`unimplemented!()` reachable
  outside `#[cfg(test)]` in a published crate, held by `scripts/check-no-stub-panics.sh` in `make
  check-gates` and CI (624 files scanned, 0 findings; 88-assertion harness; its residual lexical
  limits named in the script header); the 20 storage stubs return a typed `QueryError` and
  `content_filtering_service.rs` is deleted; every unfinished content/base-layer item carries a
  keep/fence/remove decision (`55-BASE-LAYER-REVIEW.md`); an agent-kind run whose model lost its
  price at dispatch records `halted` with `HaltReason::ModelUnpriced` (M-B-31); boot warns once per
  unpriced reachable model, stored agent versions included; the `claude-opus-4-8` `reasoning: false`
  seed verified correct, not changed; hermetic `build_run_api_persists_*` tests through a
  `pub(crate)` engine-port seam, the cancel test synchronised on `is_registered` instead of a sleep,
  one `SELF_HOSTED_PROVIDERS` list, a 13-combination `paladin-llm` feature matrix clean, all eight
  crate-level `#![allow(rustdoc::…)]` removed with both rustdoc bars green and ADR-0033 amended
  (FIXES-01 … 03, 05, 06, TESTS-01 … 06, CIREL-08) — Phase 55, verified 2026-11-02. FIXES-04
  (`RunStatusValue::Cancelled`) re-homed to the next minor under D-05, because both eval enums are
  exhaustive and the variant would be a breaking change; WINDOWS row 73 fixed, row 67 waived.
- ✓ Dogfood findings — the 36 `DF-nn` entries of `.project/v0.11.1/02-dogfood-findings-log.md`
  (the maintainer's runs, the unkeyed and keyed first-run walks on the published `0.11.0` crates,
  the local coverage walk and the web3sec return against `70657919`) each carry a final disposition
  (24 `in v0.11.1`, 10 `out` with a todo pointer, 2 duplicates), held append-only and checked by
  `scripts/check-findings-log.sh` (43-assertion harness, outside `check-gates`); every S1/S2 fixed
  before the tag: whole-config startup log replaced by `settings_summary` and five config types given
  a redacting `Debug` (DF-07, M-B-36, §11.8 rotation step); `paladin-server` validates after the
  `APP_*` overlay and before any listener (DF-08/DF-26, M-B-37/38); one provider-probe module with
  reply redaction and no redirects (DF-19); `config.example.yml` round-trips through both loaders
  with every optional key (`tests/config_example_roundtrip.rs`, 14 tests)
  (DOGF-01 … DOGF-06) — Phase 56, verified 2026-11-04, no new ADR. Owner calls at UAT: DF-18 stays
  S3 / re-homed, the devcontainer coverage figure satisfies DOGF-05. Residual: a pre-existing
  `sk-proj-…` key literal in `.project/…/LIVE_API_TESTS_FIX.md` surfaced by the security scan,
  escalated to the maintainer.
- ✓ Register hygiene close-out — `WINDOWS.md` at `open_count: 0` (108 rows: 55 fixed, 53 waived;
  rows 56/68/69/79 dispositioned on superseding evidence, every other open row closed on re-run
  tests or CI job ids, waived in the D-03 `Re-homed: owner=…revisit=…basis=` shape, or re-homed
  with an owner and a date; the 57-10 triage minted rows 101-108); zero undispositioned review
  warnings across the thirteen archived Phase 38-51 reviews, held by
  `scripts/check-review-dispositions.sh` (`checked 51 finding(s) across 13 review file(s);
  0 failure(s)`; register 43 closed / 8 waived / 0 open) with its 25-assertion shell harness under
  `make test-shell-guards`; six gap-closure fixes landed as code rather than waivers (45 WR-04
  terminal-event ordering, 51 WR-01 effort-refusal label, 41 WR-01 treasurer notice give-back,
  43 WR-01/WR-04/WR-05 fence-marker TTL, cadence zero-delay and failure recording; M-B-41…M-B-47);
  Phase 45 and 51 SUMMARY frontmatter carries STORE-02 and REASON-02/03/05/06; the three diagnosed
  debug sessions archived as resolved; the bounded Phase 40 judgment-tier read recorded
  (`57-JUDGMENT-READ.md`, 26 rows, owner confirm-all) and the Phase 42 subset accepted as-is;
  the four `zip 3.0.0` RustSec exceptions (0367/0368/0369 and the new 0429) re-checked against
  `utoipa-swagger-ui` 10.0.2 (still `zip ^9` behind a utoipa 6 migration) and re-dated to
  2027-03-31 with `make security` green (REG-01 … REG-06; F1–F5) — Phase 57, verified 2026-11-05,
  ADR-0063 amended, no new ADR. Code review (`57-REVIEW.md`, non-blocking): one critical carried
  into Phase 58's inbox — the run worker writes `Completed`/`Failed` before the outcome, so a
  failed outcome write followed by the new nack is dropped as a stale terminal message on
  redelivery (CR-01) — plus an empty `APP_TREASURER_ALLOWANCE_WEBHOOK_SECRET` wiping a YAML
  secret (WR-01) and lenient evidence tokens in the disposition checker (WR-02). The
  `Generated SDK Clients smoke` CI job is red on the phase head and owned by no row.
- ✓ Crate release — the Phase 57 carry-overs dispositioned first (the SDK smoke fixed CI-side
  in 58-01 by building the generated TypeScript client in its own directory; CR-01 and WR-01
  re-homed as dated todos, WR-02 fixed by tightening the disposition checker's evidence rule); a
  135-row pre-tag disposition register (`58-AUDIT-DISPOSITIONS.md`: 52 fixed, 37 waived, 46
  re-homed, verifier `58-check-register.sh` at 0 failures) with one owner-named,
  `recheck_by: 2026-11-09` todo per re-home (D-09); the `check-doc-models` gate retiring `gpt-4`
  from 116 copyable sites; the credential fields of nine config types no longer serialised and
  `RedisQueueConfig` / `MinioConfig` given a redacting `Debug` (M-B-48…M-B-52, the maintainer's
  "fix before tag" on 56 WR-03/04/09 and R-95); the `sk-proj-…` literal scrubbed, the key rotated
  2026-11-05 on the maintainer's statement, no history purge; the eight F-58-08 CodeQL alerts
  (`rust/cleartext-logging`, false positives) governed in `CODEQL-DISMISSALS.md`; the lockstep
  bump to `0.11.1` as three commits held by `check-version-strings` (52 strings, a one-line
  `openapi.json` diff), twelve changelogs stamped to the tag day; MIGRATION §11.8
  `### Library consumers: v0.11.0 → v0.11.1` in the maintainer's pointer-list wording; the pre-tag
  audit `passed` after `AUDIT=validate-first` validated Phases 54 and 56; and the release itself —
  PR #64 merged by the maintainer with a merge commit, annotated tag `v0.11.1` on `251303bcd`,
  `release.yml` 12/12 jobs, 12/12 crates registry-verified with `trustpub_data`, a keyless
  scratch-crate smoke, SHIP-08…10 ticked on a live re-read (SHIP-08 … SHIP-10) — Phase 58,
  verified 2026-11-06 (5/5), no new ADR. Advisory residuals (`58-REVIEW.md`, 0 critical, 5
  warnings): §11.8's "without changing source" is true at compile time while a
  serialise-then-deserialise round trip of `MinioConfig` / `EmailAdapterConfig` no longer works
  (WR-02, stated in M-B-50/51); `OtelConfig.headers` still serialises (WR-01).

**Treasurer Spend Governance — shipped v0.11.0, closed 2026-10-27; crates at `0.11.0`**
(Phases 38-51, 174 plans, 63/66 requirements verified, ADOPT-01…03 superseded). Archive:
`.planning/milestones/v0.11.0-ROADMAP.md`. Requirements:
`.planning/milestones/v0.11.0-REQUIREMENTS.md`. Audit:
`.planning/milestones/v0.11.0-MILESTONE-AUDIT.md` (status `tech_debt`, 0 gaps).

- ✓ Operator-configured per-model pricing → exact i64 nano-unit currency cost through a
  `PricingLlmAdapter` decorator; `cost_estimate`, `PaladinResult.cost`, trace and herald cost
  populated end to end, `None` for an unpriced model (PRICE-01 … PRICE-03; FUT-08) — v0.11.0,
  Phase 38, ADR-0052/0053
- ✓ Durable spend ledger (`TreasuryLedgerPort`: in-memory / SQLite / Postgres under one contract
  suite), one aggregated settlement per superstep attempt and one per priced agent-loop call,
  `CostDto` on `GET /runs*` and the agent-execute routes; HTTP exposes per-run cost only (audit G1)
  (LEDGR-01 … LEDGR-04) — v0.11.0, Phase 39
- ✓ API key → tenant on the `Principal`, every run attributed to its submitter, tenant-scoped run
  reads inside each adapter's keyset query, `AuthConfig::validate()` at boot (TENANT-01 … 02,
  PLAT-07) — v0.11.0, Phase 40, ADR-0054; `/v1/threads/*` scoping deferred (row 58)
- ✓ `Treasurer` with rolling tumbling-window per-tenant / per-API-key allowances and an optional
  lifetime cap, refused at admission (`429 allowance_exhausted`, store-clock `Retry-After`) on every
  spend-starting route, schedules attributed to their creator, one durable deduped warn notice per
  window delivered as trace event, herald line and signed webhook (ALLOW-01, 02, 04) — v0.11.0,
  Phase 41, ADR-0056
- ✓ Mid-run halt at the superstep boundary through `SpendGuard`, durable typed `halt_reason`,
  fork-as-resume from the Halted Waypoint, Treasurer-derived per-run `TokenBudget` ending agent
  runs with `AllowanceHalted`, `422 model_unpriced`, SSE `done` carrying `cancelled` / the halt
  reason (ALLOW-03, 05, PLAT-09) — v0.11.0, Phase 42, ADR-0057 (ALLOW-03 agent-loop checkpoint
  wording under the operator's accepted override of 2026-10-07)
- ✓ Cadence: per-(provider, model) 429 pacing honouring `Retry-After`, no in-adapter retries,
  Redis-shared Lua pacing proven live in CI, outage-resilient degradation, fenced stampede lock
  coalescing cache misses (PACE-01 … PACE-05; FUT-09) — v0.11.0, Phase 43, ADR-0058
- ✓ Legacy Battalion `RetryPolicy` / `ErrorStrategy` / `NodeError` / timeouts and
  `PaladinError::LlmError(String)` removed; per-attempt Aegis bounds through one runner, typed
  `node_errors`, `transience()` as the one classification source (LEGACY-01 … LEGACY-04) —
  v0.11.0, Phase 44, ADR-0059 (X-03 superseded for Phase 44 only)
- ✓ RustFS `1.0.0` replaces the terminal MinIO pin everywhere, proven by an 11-case
  `FileStoragePort` contract suite that cannot pass vacuously (STORE-01 … STORE-03; FUT-10) —
  v0.11.0, Phase 45, ADR-0055
- ✓ `Runnable::Agent` runs stream SSE events and enqueue webhook deliveries (PLAT-08, row 31
  closed); tracing sink serialisation optimised and re-measured at +19.36 % / +16.19 %, accepted
  against PRD 07's ≤ 3 % bar (OBS-05, row 61 waived — the bar is not met) — v0.11.0, Phase 45
- ✓ Base entity rename `Node<T>` → `Entity<T>` (payload `node` → `data`, serde read-aliases proven
  on captured v0.10 JSON and a Citadel snapshot), five base items retained with a written reason,
  "node" reserved for the graph sense and pinned by `tests/entity_rename_guard.rs`
  (ENTITY-01 … ENTITY-05) — v0.11.0, Phase 48, ADR-0060
- ✓ Compile-only consumer-surface muster proven red first and wired into the gates; MIGRATION
  consumer note (ADOPT-04 … ADOPT-05) — v0.11.0, Phase 49; ADOPT-01 … 03 superseded by the single
  web3sec move to `v0.11.0` (owner, 2026-10-14)
- ✓ Provider parity: any agent moves between nine providers by configuration or the build refuses
  naming provider, model and parameter; dated `ModelProfile` registry seeded only from live probes;
  `create_from_config`; typed refusal, `LlmResponse.reasoning`, per-hop fallback models,
  vendor-total usage reconciliation, `max_completion_tokens`; nine adapters in the conformance
  suite, live smoke and the "Switching providers" page (PARITY-01 … PARITY-08) — v0.11.0, Phase
  50, ADR-0061 (amending ADR-0004)
- ✓ Consumer-surface readiness: the Aegis family on the facade, nine `*Config::new(api_key,
  model)` shapes harmonised as a registered clean break, the muster extended with a red proof,
  §9.8 gaps closed, a pacing-only composition path, `claude-opus-4-8` / `deepseek-v4-pro` and 48
  further ids seeded (SURFACE-01 … SURFACE-06) — v0.11.0, Phase 50.1
- ✓ Adjustable reasoning effort: one provider-neutral `ReasoningEffort` per request, agent and
  provider sent exactly in each vendor's wire form or refused before HTTP
  (`LlmError::UnsupportedParameter`), `LlmPort::check_reasoning` pre-judge, requested/effective
  effort on response and trace, Kimi silent-no-op regression test, "Reasoning Effort" page
  (REASON-01 … REASON-07; REASON-06 with Anthropic `Budget(n)` override-only and Gemini 2.5
  `Unmeasured`, owner-accepted 2026-10-23) — v0.11.0, Phase 51, ADR-0062
- ✓ Docs currency: twelve crates on the release pages, `paladin-eval` publishing rows, CHANGELOG
  heading dates, `MIGRATION.md` section 10 above the frozen §9, Treasurer book page and
  configuration reference, eight v0.10.0 Nyquist files reconciled, the three v2 debt lines as
  WINDOWS rows (CURR-22 … CURR-25) — v0.11.0, Phase 46
- ✓ `v0.11.0` tagged on merge commit `70657919`, release run `40396108246` green, all 12
  publishable crates on crates.io at `0.11.0`, CHANGELOG and MIGRATION complete, publish-order
  gate green, `Coverage` 92.74 % (SHIP-07) — v0.11.0, Phase 47

**Durable Agent Execution Runtime — shipped v0.10.0, closed 2026-09-23; crates at `0.10.1`**
(Phases 22-37.1, 231 plans, 88/89 requirements verified, SHIP-05 superseded). Archive:
`.planning/milestones/v0.10.0-ROADMAP.md`. Requirements:
`.planning/milestones/v0.10.0-REQUIREMENTS.md`. Audit:
`.planning/milestones/v0.10.0-MILESTONE-AUDIT.md` (status `tech_debt`, 0 gaps).

- ✓ Battlefield typed state, the `WarGraph`/`WarEngine` superstep engine with bounded cycles and
  deterministic delta merge, one `Waypoint` per superstep across in-memory/SQLite/Postgres stores
  under a shared 13-function contract suite, zero-re-execution resume (with `FrontierSnapshot`
  and `MusterProgress`), the legacy string bridge, engine seams, `MIGRATION.md` skeleton, semver +
  MSRV CI jobs; BUG-03/BUG-04 fixed test-first and MSRV measured at 1.88 (ENG-01 … ENG-08) —
  v0.10.0, Phases 22 + 22.1
- ✓ BUG-01 fail-closed edge conditions behind a registered-evaluator mechanism, `Directive`/`NextStep`
  node-driven routing with a bounded Goto loop, Muster fan-out into the same superstep, nested
  Battalion subgraphs, LLM-evaluated routing and semantic Commander selection off by default
  (CF-01 … CF-05) — v0.10.0, Phase 23
- ✓ Parley suspend into `AwaitingInput` Waypoints, total-before-write resume validation, first-class
  `NodeSpec::Gate`, Chronicle replay/fork with byte-for-byte mainline immutability, batch-wide
  graceful shutdown, thread HTTP endpoints (HITL-01 … HITL-05) — v0.10.0, Phase 24
- ✓ `Transience`/`NodeError`/`Aegis` value types, table-driven transience on every error enum,
  fail-closed retry-predicate and error-handler registries, `map_http_status` redact-then-bound
  classification for all nine adapters, per-attempt `AttemptRecord`s, `FallbackLlmAdapter`, node
  caching in-memory + Redis under one contract suite (FT-01 … FT-06) — v0.10.0, Phase 25
- ✓ Ordered `ExecutionMiddleware` chain proven byte-identical on the empty chain, twelve built-ins
  under `AgentRuntimeConfig`, `LlmRequest` builders + `ResponseFormat` on four adapter paths,
  the `Vault` vocabulary and `InMemoryVault`, `Guardrail`, summary-flagged Garrison entries,
  provider-conformance close-out, `reasoning_agent` preset (RT-01 … RT-07) — v0.10.0, Phase 26
- ✓ `POST /v1/runs` end to end on `RunRepositoryPort` (SQLite + Postgres, 14-clause suite; the
  partial unique index is the 409 invariant), `RunQueuePort` (in-memory + Redis Lua),
  `RunWorkerPool` with lease heartbeats and resume-not-restart, `WarGraphDoc` + schema, seven
  config-gated subsystems, `CancellationProbe`, resume re-enqueue by `run_id`, versioned
  assistants, schedules, HMAC webhooks with the SSRF guard, generated-client gate (PLAT-01 …
  PLAT-06) — v0.10.0, Phase 27 (re-verified after 8 gap-closure plans; WR-02/WR-03 waived)
- ✓ Twelve-variant `TraceEvent`/`TraceRecord`, panic-isolated `CompositeSink`, `TraceDispatcher`,
  `TraceConfig`/`OtelConfig`, `RunTracePort` with three adapters, default-on `LogTraceSink` and the
  `RUN_TRACE_EMITTER` task-local, `GraphShape` → Mermaid/DOT golden-frozen, the `paladin-eval`
  crate (scenario format, `ScenarioLlm`, twelve evaluators) (OBS-01 … OBS-04) — v0.10.0, Phase 28
  (tracing overhead accepted at +22 %/+18 % vs ≤ 3 %, D-16; re-measured in Phase 45: +19.36 %/+16.19 %, 45-BENCH-EVIDENCE.md)
- ✓ `MIGRATION.md` complete with a placeholder grep-gate, `v0_9_config_boot` compat test, OpenAPI
  golden diff over the six v0.9 routes, doc-08 protocol run (138-row evidence table), row-level
  `semver` job, real `make publish-dry-run`, `WINDOWS.md` triaged to `open_count: 0` (SHIP-01 …
  SHIP-04) — v0.10.0, Phase 29
- ✓ Units-plain/roles-medieval vocabulary rule, `Commissary` ADR-0049 + mdBook page, `Treasurer`
  reservation ADR-0050, `max_tokens` table, `Quartermaster` purge, X-03 supersession ADR-0051
  (VOCAB-01 … VOCAB-07) — v0.10.0, Phase 30
- ✓ Six-field `TokenUsage` carried losslessly port → `RunFinished` → heralds → HTTP, `from_total`
  deleted, terminal-chunk streaming usage parity on every adapter, §9.2 + allowlist rows
  (ACCT-01 … ACCT-05) — v0.10.0, Phase 31
- ✓ `TokenCounterPort::is_exact`, `Commissary::new` reading exactness from the port, legacy
  `TokenCounter`/`TokenCounterFactory` retired, one shared `resolve_context_window` behind both
  `Commissary` and `HistoryTrimmer` (PRIM-01 … PRIM-05) — v0.10.0, Phase 32
- ✓ RAG rationed through `Commissary::dispense` with rank-order priorities, shed records and one
  omission marker, proptest + ungated integration test, Phase 29 gates re-sealed (COMM-01 … COMM-04)
  — v0.10.0, Phase 33
- ✓ Documentation currency: the read-only `34-AUDIT.md` inventory (94 mdBook / 143 rustdoc / 122
  example rows), every mdBook row closed (engine guide, CLI appendix from live `--help`), `cargo
  doc` 65 → 0 warnings and `--all-features` 77 → 0 errors, 14 new example programs, 101/101
  public-API doctests gated, deferred registers walked to `open_count: 0` (CURR-01 … CURR-21) —
  v0.10.0, Phases 34, 35, 36, 36.1
- ✓ `v0.10.1` released through `release.yml` via Trusted Publishing: publish-order defect and
  `EPIPE` race fixed and gated, offline `cargo metadata` publish-order gate in `make check-gates`
  and CI, all 12 publishable crates registry-verified, three `0.10.0` orphans yanked and
  registered (SHIP-06) — v0.10.1, Phase 37.1
- ~~SHIP-05~~ **superseded** — "v0.10.0 is released" never became literally true (tag `v0.10.0`
  published 3 of 12 crates; its pipeline cannot complete forward); the outcome is SHIP-06's.
  Deliberately unticked at source — Phase 37, 2026-09-18

**Security Tooling — shipped v0.9.0, 2026-09-01** (Phases 18-21, 25 plans, 20/20 requirements
verified). Archive: `.planning/milestones/v0.9.0-ROADMAP.md`. Requirements:
`.planning/milestones/v0.9.0-REQUIREMENTS.md`. Audit:
`.planning/milestones/v0.9.0-MILESTONE-AUDIT.md` (status `tech_debt`).

- ✓ A Rust SAST measured against a five-class planted-vulnerability probe before any adoption
  decision, with the disqualifying verdict recorded version-scoped and evidence-cited, the scan
  retained advisory-only behind a governed dismissal register, and every "no Rust SAST" record
  rewritten to the measured outcome (SAST-01 … SAST-04) — v0.9.0
- ✓ crates.io publishing authenticated per run via OIDC under a protected environment, the
  eleven-crate publish set reconciled (`paladin-herald` bootstrapped), the new path proven by a
  real publish before the old token was revoked and deleted in ratchet order, and the silent-skip
  green publish branch removed (PUB-01 … PUB-05) — v0.9.0
- ✓ A pre-publish consistency gate that blocks `cargo publish` until tag, manifests, changelogs
  and the tagged SHA's CI conclusion agree; same-tag re-runs as the supported recovery;
  registry-state already-published detection; per-crate outcome reporting with a no-crate-moved
  failure; and a rehearsed stuck-halfway runbook with a yank policy (PUBOPS-01 … PUBOPS-05)
  — v0.9.0
- ✓ Release artifacts made real and verifiable: curated-changelog release body with no git-log
  fallback, feature-correct binaries with existence asserts, digest-bound container image,
  aggregated checksums with verification instructions, stated SBOM scope, archived actions
  removed, all proven on a throwaway tag end-to-end (ARTIFACT-01 … ARTIFACT-06) — v0.9.0

**Milestone 2-12 close-out & Provider Expansion — shipped v0.8.0, 2026-08-24** (Phases 5-17,
149 plans, 65/65 requirements verified). Archive: `.planning/milestones/v0.8.0-ROADMAP.md`.
Requirements: `.planning/milestones/v0.8.0-REQUIREMENTS.md`. Audit:
`.planning/milestones/v0.8.0-MILESTONE-AUDIT.md` (status `tech_debt`).

- ✓ Milestone 2-3 recorded as 118 `file:line` verdicts, the three unverified blocks verdicted, and
  the Milestone 3 epic-numbering defect fixed at source (VERIFY-01 … VERIFY-06) — v0.8.0
- ✓ Grove routing honours its configured provider, with the no-fallback guarantee reachable from
  `GroveExecutionService::execute()` rather than only from an internal helper (CLOSE-01 … CLOSE-03)
  — v0.8.0
- ✓ The workspace's real shape recorded — ten library crates plus `doc-examples` plus the root
  facade — with four variant pairs and two policy questions answered, and every binary target given
  a documented purpose (ARCH-01 … ARCH-07) — v0.8.0
- ✓ Five verified defects closed: the broken API-surface CI job, missing deprecations, disabled
  `paladin-ports` doctests, leaked CLI dependencies, and duplicate `TokenUsage` collapsed to one
  canonical definition (DEBT-01 … DEBT-05) — v0.8.0
- ✓ Four divergent RustSec exception sets reconciled into one register with a mechanically enforcing
  guard, the licence posture settled, and the duplicate audit job deleted (SEC-01 … SEC-05,
  SUPPLY-01 … SUPPLY-03) — v0.8.0
- ✓ Milestones 7-8 and 9-12 recorded — 86 and 120 cited rows — with the 2026-06-04 reconciliation
  made authoritative and thirteen "never implement as written" entries made unmissable
  (HARD-01 … HARD-07, ORCH-01 … ORCH-05) — v0.8.0
- ✓ Every deferred item and removed feature given a decision rather than a rating, and the
  Milestone 9 candidate list triaged (FACADE-01 … FACADE-04) — v0.8.0
- ✓ The agent API's advertised capabilities made real — the token mechanism, the multi-replica
  store warning, and the LLM capability flag (WEB-01 … WEB-04) — v0.8.0
- ✓ The quality gates Deferred-QA Epic 25 specified and nobody started, now built and measuring:
  `coverage`, `cli-tests`, `bench-check`, `actionlint`, with the 82% floor single-sourced
  (PIPE-01 … PIPE-05, DEFER-01 … DEFER-03) — v0.8.0
- ✓ Milestone 11's documentation currency settled by content, and the 311-line architecture
  document dispositioned by ADR-0047 (DOCS-01 … DOCS-04) — v0.8.0
- ✓ Six new feature-gated LLM provider adapters — Kimi, Qwen, Grok, Ollama, Gemini and a generic
  operator-configured OpenAI-compatible provider — each meeting the full `LlmPort` contract, taking
  the shipped set from three providers to nine (PROV-01 … PROV-04) — v0.8.0
- ✓ Branch protection applied and verified live: three rulesets, `main` protected with 44 required
  contexts and no bypass on the merge gate, after a fast-forward reconciled a trunk 921 commits
  behind (Phase 15.1, SC1-SC7 — no REQ-IDs by recorded decision) — v0.8.0

**Milestone 1 close-out — shipped v0.7.1, 2026-08-04** (Phases 1-4, 38 plans, 25/25 requirements
verified). Archive: `.planning/milestones/v0.7.1-ROADMAP.md`. Audit:
`.planning/milestones/v0.7.1-MILESTONE-AUDIT.md`.

- ✓ Reconciled `.planning/` against shipped v0.7.0 code; cited status ledger covering every
  outstanding Milestone-1 task item with `file:line` verdicts (RECON-01, RECON-08) — v0.7.1
- ✓ One recorded answer per competing variant pair — `BattalionConfig`, `BattalionResult`,
  Formation minimum Paladin count, temperature range, Herald trait signature, coverage gate —
  each an evidence-cited ADR (RECON-02 … RECON-07) — v0.7.1
- ✓ Residual functional gaps closed — Chain of Command completion and tests, Battalion
  integration/performance tests, Herald on the Battalion execution path, Commander result
  normalization, the failing Auto-selection test, Garrison final validation, and the reconciled
  type definitions applied in code (GAP-01 … GAP-07) — v0.7.1
- ✓ Quality numbers made real — 85.92% workspace coverage against ADR-0006's 84% floor, 4 of 5
  zero-coverage first-party files closed, `#[ignore]`d Commander error-path tests activated, all
  five MCP failure modes tested, benchmarks re-enabled with a P50/P95/P99 baseline
  (QUAL-01 … QUAL-05) — v0.7.1
- ✓ Release coherence — version and edition agreement across all twelve manifests, advisory
  posture with written rationale, documentation review with a measured 15-minute quickstart, and
  the gate suite measured green at 2,924 tests / 185 doc tests / 47 example targets
  (REL-01 … REL-05) — v0.7.1

Prior shipped work, in the v0.7.0 workspace. Full per-requirement ledgers:
`.planning/REQUIREMENTS.md` →
*Milestone 1 as-shipped ledger* (115 IDs), *Milestone 2-3 as-shipped ledger* (118 IDs),
*Milestone 4-6 as-shipped ledger* (115 IDs), *Milestone 7-8 as-shipped ledger* (86 IDs) and
*Milestone 9-12 as-shipped ledger* (120 IDs) — **554 requirement IDs in total, all accounted
for.**

**Milestone 1 — the MVP framework** (confirmed by task-list checkbox state, 1,817 of 1,857 items,
and the codebase map):

- ✓ Paladin domain foundation — entity, builder, config, port, execution service with reasoning
  loop / retry / circuit breaker / stop words / timeout, error types, tracing, mock LLM (Epic 1)
- ✓ Garrison memory — entries, windowing and eviction, port + long-term port, in-memory and
  SQLite adapters, tokenizer-based counting, Paladin integration, config, errors (Epic 2)
- ✓ Arsenal tool system — Armament/Call/Result domain types, ports and registry, MCP client and
  transports, builder integration, timeout/concurrency controls, graceful degradation, context
  injection (Epic 3)
- ✓ Battalion orchestration — Formation, Phalanx, Campaign, error strategies, retry policy,
  status, logging, cancellation (Epic 4; Chain of Command verified in Phase 2 via GAP-01 —
  commander specialist selection, fallback survival and synthesized answer, with tests across
  all four delegation strategies)
- ✓ Commander strategy router — strategy enum, construction validation, Auto rule-based
  selection, unified `execute()`, error strategies, config passthrough, service composition
  (Epic 5)
- ✓ Provider expansion — capability-aware `LlmPort`, DeepSeek and Anthropic adapters, provider
  factory and per-Paladin selection, backward compatibility, error mapping, docs (Epic 6)
- ✓ Citadel state persistence — Paladin and Battalion state serialization, autosave, restore,
  checkpoint resumption, port and file adapter, state directory management (Epic 7)
- ✓ Herald output formatting — trait, JSON/Markdown/Table formatters, registry, streaming,
  configuration, default + per-execution override, error fallback (Epic 8)
- ✓ Armory CLI — `paladin agent|battalion|arsenal` command tree, YAML config schema, env-var
  API keys, validation and exit codes, output formatting, interactive prompts (Epic 9)
- ✓ Validation and documentation — integration test infrastructure, rustdoc and doc tests,
  24 user/technical docs, 22 examples, multi-arch Docker, Kubernetes manifests, GitHub Actions
  release and integration workflows (Epic 10) (**Amended by Phase 4, dated 2026-08-03, citing
  `04-release-measurement.md`**: "22 examples" restates the same Milestone 1 Epic 10 validation
  report amended above and in the Overview; the shipped tree carries 47 `.rs` files under
  `examples/`, 4 declared `[[example]]` targets, 0 crate-level `examples/` directories. See the
  Overview amendment for the full figure and precedence-order rationale.) *(Corrected 2026-09-18,
  Phase 36.1: those figures are themselves stale — the tree now carries **62** `.rs` files under
  `examples/`, **8** declared `[[example]]` targets, and `paladin-llm` ships its own `examples/`
  directory (`crates/paladin-llm/examples/live_vendor_smoke.rs`); no other crate under `crates/`
  does.)*

**Milestones 2-3 — the capability build-out and its completion** (component-level file evidence in
the tree, verified by direct inspection on `release/v0.7.0`; per-criterion confirmation is Phase 5):

- ✓ Sanctum long-term memory — `EmbeddingPort`, OpenAI embedding adapter, `SanctumPort`,
  in-memory and **Qdrant** adapters (`qdrant-client` 1.14, `qdrant` feature), Memory/MemoryType/
  decay domain model, configuration (Epics 11-12). The Epic 11 summary's "Qdrant DEFERRED" record
  is stale — `intel/code-verification.md` verifies it shipped.
- ✓ RAG pipeline — `RagRetrievalService`, `MemoryExtractionService`, `MemoryExtractionStrategy`,
  `RagConfig`, builder wiring (`with_sanctum`, `with_embedding_port`), context injection in the
  documented execution flow (Epic 12)
- ✓ Sentinel vision and documents — `VisionContent`/`ImageDetail`/`VisionRequest`/`VisionError`,
  OpenAI and Anthropic vision modules, **two coexisting ports** (`vision_llm_port.rs`,
  `vision_port.rs`), both Paladin entry points (`enable_vision`, `execute_with_vision`), PDF
  extractor, `DocumentPort`, CLI `--image`/`--document` (Epics 13, 20). The Milestone 3 release
  notes list this as unshipped Milestone-4 work; that is a stale forward-look.
- ✓ Autonomous agents — `MaxLoops::{Fixed, Auto}` enum, `PlanningService`, `TaskPlan`/`Subtask`,
  `PromptGenerationService`, `TemperatureService` with task-type bands, `HandoffService`,
  `HandoffStrategy`, the handoff tool, `AutonomousConfig` (Epics 14, 21)
- ✓ Conclave (mixture-of-agents) — domain model, parallel expert execution service with retry and
  partial success, Commander strategy, CLI/YAML, examples (Epic 15). Verified shipped against
  129 unchecked task items.
- ✓ Council and Grove — Council domain model with turn strategies and termination conditions plus
  its execution service; Grove with trees, tree agents, keyword/semantic/LLM routing and its
  execution service; both wired into Commander with examples and integration tests (Epic 16)
- ✓ Maneuver Flow DSL — grammar, lexer/parser/AST, `Maneuver` domain model, recursive execution
  service, ASCII and Mermaid visualizer, top-level CLI command group (Epic 17)
- ✓ CLI consolidation and enhancement — `src/cli` deleted and everything consolidated under
  `src/application/cli/`; `onboarding`, `setup-check`, `features`, `muster`, `council` and
  `maneuver` commands; rich formatters with `insta` snapshot tests (Epics 17.5, 18)
- ✓ Herald consolidation — placeholder types removed from `herald.rs`, real domain types imported,
  `TokenUsage` extracted to its own container (Epic 19)
- ✓ Battalion and Commander hardening — `PaladinRegistry` port and in-memory adapter,
  per-Paladin timing and token metrics on `BattalionMetadata`, Commander metadata export
  (Epic 22). One gap remains — see Active.
- ✓ CLI config and infrastructure completion — YAML garrison and arsenal/MCP configuration wired
  into `PaladinBuilder`, `MockLlmAdapter` and `MockArsenalPort`, three-tier test strategy,
  `SchedulerPort` with a `tokio-cron-scheduler` 0.13 adapter, content-deliverer scheduling
  (Epic 23). The most reliably complete epic in the run-2 corpus.
- ✓ Test hardening — benchmarks relocated into per-crate `benches/`, CLI snapshot suite, live-API
  test suite behind a feature flag (Epic 24)

**Milestones 4-6 — the refactor that restructured Milestones 1-3** (the best-evidenced block in
this planning set: 22 claims verified directly against `Cargo.toml` contents, type definitions and
file existence during ingest run 3, recorded in `intel/code-verification.md`):

- ✓ Feature-flag expansion — `default = ["llm-openai"]` replacing the old three-flag default;
  per-provider `llm-openai` / `llm-anthropic` / `llm-deepseek` / `llm-all`; subsystem flags
  `content-processing`, `web-server`, `notifications`, `vision`; a `full` convenience flag; and a
  `feature-flags.yml` CI matrix. The planned `mcp-arsenal` flag was **eliminated** by a dated PRD
  note and no MCP flag exists (Milestone 4 Epic 1)
- ✓ CLI isolation — a single `cli` feature gating the whole `src/application/cli/` tree, and
  `[[bin]] paladin-cli` with `required-features = ["cli"]`, plus a `cli_isolation` test target run
  in CI. Three CLI-only dependencies are still unconditional — see Active (Milestone 4 Epic 3)
- ✓ API-surface tooling — `scripts/{extract-public-api,check-api-surface,check-deprecations,check-all-examples}.sh`,
  `final-api.txt`, `api_surface_current.txt`, and the stable-API catalogue (now an mdbook chapter).
  The CI job that consumes them is broken — see Active (Milestone 4 Epic 2)
- ✓ Cargo workspace — root `[workspace] members = [".", "crates/*"]` with `resolver = "2"` and a
  full `[workspace.dependencies]` pin set; `paladin-core`, `paladin-ports`, `paladin-battalion`,
  `paladin-llm` and `paladin-memory` all extracted, `src/application/ports/` **fully deleted**
  (no shim), `paladin::prelude` shipped, and a `crate-isolation` CI job proving each crate builds
  alone (Milestone 5, all six epics)
- ✓ Upward-dependency resolution — `PaladinResult`, `StopReason`, `TokenUsage`, `RegistryError`
  and `HandoffError` moved into `paladin-core` with the ports reduced to re-exports, per the
  corpus's only Approved-status decision record. `PaladinError` was deliberately excluded
  (Milestone 5 Epic 1)
- ✓ Config decomposition — `application_settings.rs` **deleted** and replaced by per-domain
  modules split across the facade (`src/config/`), `paladin-memory` and `paladin-llm`, with an
  `EnvOverridable` trait and a `read_env` helper replacing ~30 copies of the env-override pattern
  (Milestone 6 Epic 1)
- ✓ Orchestration relocation — six manager-layer services moved out of
  `src/core/platform/manager/` and renamed to `*Orchestrator`, landing under
  `src/application/services/`; the manager module retains only `content_service`, `event_manager`
  and `user_service` (Milestone 6 Epic 2)
- ✓ Maneuver DSL co-location — the lexer, AST, parser, domain type, execution service and
  visualizer all consolidated under `crates/paladin-battalion/src/maneuver/`, and every parser
  reference removed from `paladin-core`. This **reverses** a Milestone 5 requirement that had just
  moved the parser into `paladin-core` (Milestone 6 Epic 3)
- ✓ `CircuitBreaker` relocation — moved to `src/infrastructure/resilience/`, with the old
  application-layer path **intentionally retired** and no re-export left behind. A `paladin-infra`
  crate and a `CircuitBreakerPort` trait were both explicitly rejected (Milestone 6 Epic 4)

**Milestone 7 — production hardening and the first published release** (verified against the tree
during ingest run 4):

- ✓ Four further crate extractions behind a written cost-benefit gate that returned **four Go, zero
  Defer** — `paladin-storage`, `paladin-notifications`, `paladin-content`, `paladin-web`
  (Milestone 7 Epic 1)
- ✓ Production build infrastructure — `Dockerfile.chef` with a pinned `cargo-chef 0.1.77` and a
  workspace recipe, ten per-crate `make test-*` targets, a workspace feature-flag CI matrix, and a
  publish dry-run job (Milestone 7 Epic 2)
- ✓ Benchmark migration — all five suites moved into their owning crates with **zero `.disabled`
  files** left anywhere, three obsolete suites deprecated rather than restored, and a non-blocking
  `benchmark-regression-signal` CI job (Milestone 7 Epic 3)
- ✓ API stabilization through a real release — **`v0.1.0-rc.1` at commit `a9530fc`**, all ten crates
  published at `0.1.0` with a GO sign-off and docs.rs verification, and the crates.io collisions
  that forced the `paladin-ai` / `paladin-ai-core` package renames (Milestone 7 Epic 4).
  **This is history, not current state** — the tree is at `0.6.0` on `release/v0.7.0`

**Milestone 8 — facade cleanup, and a reconciliation that went further than the plan** (verified
during ingest run 4):

- ✓ 25 dead files deleted along with five orphaned directories; `src/core/` reduced to **exactly
  six files** (Milestone 8 Epic 2)
- ✓ `use_cases` → `services` renamed in **both** the facade and `paladin-content`, as a clean break
  with no compatibility alias — a workspace-wide grep for `use_cases` returns zero
  (Milestone 8 Epics 4 and 6)
- ✓ `paladin-web` consolidated on axum — actix-web removed entirely and **banned in `deny.toml`** —
  with the three delivery endpoints revived as mounted axum routes rather than deleted
  (Milestone 8 Epic 7)
- ✓ The 2026-06-04 reconciliation — **fifteen commits, ~10,250 net LOC removed, one new leaf
  crate** — which found the Epic 1 audit had mis-described ~4,400 LOC of orphaned uncompiled
  duplicates as "active bridges that stay", then executed the relocations Epic 3 had deferred to
  Milestone 9: `FileCitadel` → `paladin-memory`, MinIO/S3 and Redis → `paladin-storage`,
  `HashMapPaladinRegistry` → `paladin-battalion`, Herald formatters → the new `paladin-herald`

**Milestone 9 — classic orchestrator completion** (v0.3.0; verified against the tree during ingest
run 5, and the checkbox count of 0 open is corroborated):

- ✓ A real `execute_workflow()` at `src/application/services/orchestration/mod.rs:382`, covering
  all four `WorkflowExecutionOrder` variants and replacing four `println!`-only arms (Epic 1)
- ✓ `WorkflowRepository` output port plus a SQLite adapter with crash recovery —
  `crates/paladin-ports/src/output/workflow_repository_port.rs`,
  `crates/paladin-storage/src/sqlite_workflow_repository.rs`. Epic 1's Open Question 4 resolved by
  outcome: the adapter went to `paladin-storage`, its recorded default (Epic 1)
- ✓ Scheduler, queue and event operational validation, including the match / no-match / fan-out /
  rate-limit / trigger-to-dispatch tests against `ListenerOrchestrator` (Epic 2)
- ✓ Content processors in the **root crate** — `src/application/services/orchestration/processors/`
  — which is how Epic 3's circular-dependency Open Question actually resolved (Epic 3)
- ✓ The bidirectional content ↔ agent bridge: `OrchestratorPort` in `paladin-ports`,
  `OrchestratorBridgeAdapter` in the root crate. Its §6.1 is **the cleanest ADR-shaped section
  anywhere in the corpus** — a four-criterion comparison table, a `(CHOSEN)` column, an explicit
  decision, and the rejected option preserved as a future non-breaking enhancement (Epic 4)
- ✓ User/admin RBAC — `AuthPort` in `paladin-ports` with argon2 retained, an opaque hashed-token
  adapter in the root crate, axum auth middleware generic over `Arc<dyn AuthPort>` with RBAC tests
  (Epic 5). **Its §6.1 also recorded the trade-off that becomes WEB-02** — see Active

**Milestone 10 — CI hardening and release automation** (v0.4.0; every artefact verified, and **one
of its own acceptance criteria is false** — see Active):

- ✓ pre-commit framework, version-controlled, with a CI gate (`.pre-commit-config.yaml`,
  `.github/workflows/pre-commit.yml`, `make hooks`) (Epic 1)
- ✓ `cargo audit` reading `.cargo/audit.toml` as the single source of truth, `cargo deny check` as
  a required gate, OSV-Scanner annotate-only with SARIF upload, a CycloneDX SBOM in the release
  pipeline, `make security` (Epic 2)
- ✓ **Textbook licence-exception compliance** — the allow-list keeps six permissive licences plus
  four justified additions, each with an inline justification, and eight MPL-2.0 crates get
  per-crate `[[licenses.exceptions]]` entries rather than weakening the allow-list, on the
  reasoning that MPL-2.0 is *weak, file-level* copyleft (Epic 2 FR-14(b))
- ✓ `release.toml`, tag-triggered publishing, lockstep versioning, `make release` /
  `make publish-dry-run` / `make release-check` (Epic 3)
- ✓ Main-only tag enforcement **created in response to an incident** — the `verify-tag-source`
  guard with both workflow roots declaring `needs:` on it, plus committed GitHub rulesets for the
  main branch and release tags (Epic 5)

**Milestone 11 — documentation overhaul and publish** (v0.5.0; **92.0%, and its 26 open items are
the only genuinely open checkbox count in the entire corpus**):

- ✓ mdbook at `docs/` with mdbook-mermaid, the full nine-chapter hierarchy, GitHub Pages
  deployment and `docs/MIGRATION_LOG.md` — **the document that explains every "missing
  deliverable" runs 3 and 4 found** (Epics 1-2)
- ✓ Linkcheck as an **error**, not a warning: `warning-policy = "error"` with
  `follow-web-links = false`, after 227 broken links were repaired (Epic 3)
- ✓ All six deployment-topology pages — overview, embedded-library, battalion-orchestration,
  http-service-host, queue-worker, sidecar. **This Epic created Milestone 12**: writing the
  topology documentation surfaced a capability gap rather than papering over it (Epic 6)
- ✓ README rewritten as a concise landing page; version sync; v0.5.0 (Epics 5, 7)

**Milestone 12 — Web API** (v0.6.0; 99.0%, and all three open items are feature-branch scaffolding
while the code ships):

- ✓ Agent registry and execution API in `paladin-web`, behind the milestone's strongest
  architectural invariant — **`paladin-web` must not depend on the `paladin-ai` facade**, stated
  three times across two Epics with a mechanical verification command (Epic 1)
- ✓ Config-driven `paladin-server` binary: a consumer can start a Paladin agent HTTP service with
  only a `config.yml`, **writing no Rust** (Epic 2)
- ✓ SSE streaming, in-process async jobs, execution timeout and cancellation (Epic 3)
- ✓ Unified error envelope, health/ready endpoints, request logging with request IDs,
  CORS/body-limit/timeout layers, tower-governor rate limiting (Epic 4)
- ✓ API-key and bearer auth with constant-time comparison, per-agent `allowed_roles`, an admin gate
  on runtime registration, and a redaction test proving a key value does not leak (Epic 5).
  ~~**The bearer path is documented as JWT and implemented as opaque tokens**~~ — **resolved in
  Phase 14 (2026-08-12)**: the vocabulary was renamed to match the mechanism (ADR-0040), and the
  single-replica scope of the in-process store is now stated in the deployment artefacts (ADR-0041)
- ✓ OpenAPI generation with Swagger UI and a **committed `openapi.json` drift baseline** (Epic 6)
- ✓ `Dockerfile.server`, `docker-compose.yml`, `k8s/` manifests with liveness and readiness probes,
  a runnable `examples/http_service_host.rs`, and the deployment-topology docs updated to the
  shipped API — every pre-M12 disclaimer ("ships no agent-execution", "yours to compose") returns
  zero grep matches (Epic 7)
- ✓ `rmcp` 3 migration — the Arsenal MCP client resolves `rmcp` 3.12.1 on caret `"3.12"` with OAuth
  (`auth`) off, RUSTSEC-2026-0457 and -0462 exception rows deleted (SEC-07); Streamable HTTP
  responses bounded by pinned 16 MiB JSON / 64 KiB error / 16 MiB SSE-event constants (SEC-08);
  redirects never followed and remote error text redacted-then-bounded to 512 characters with
  credentials held in zeroized `RemoteSecrets` (SEC-09) — Phase 60
- ✓ Durable-runtime correctness — a terminal status and its outcome are written in one atomic
  `RunRepositoryPort::transition_with_outcome` step in all three adapters, and a landed terminal
  commit is never re-executed or re-settled (FIXES-07, under the D-18 reading: a terminal write
  refused before it applies re-executes once under the next attempt, so an agent-kind run can
  spend twice in that case); a dropped admission cannot give back a committed run's allowance
  (FIXES-08); the fence-marker TTL cap is accepted in ADR-0058 (FIXES-09); the two cancel tests
  and `treasury_spend_prints_one_row_per_currency` are fixed by construction (FIXES-10,
  FIXES-11, flake cause not established); an unquoted Treasurer money value with more than 15
  significant digits is refused at load (FIXES-12); `RunStatusValue::Cancelled` exists with its
  MIGRATION 12.2 row (FIXES-04) — Phase 61

### Active

**Milestone v0.12.0 "Hardening, Provider Completion and Local Embeddings" (started 2026-12-02).**
Requirement IDs are minted in `.planning/REQUIREMENTS.md`; the scope is *Current Milestone* above.

- [ ] Security upgrade: ~~`rmcp`~~ (done, Phase 60), `sqlx`, `utoipa` / `utoipa-swagger-ui`, the
      `chrono` disposition, OSV alerts 23-25; interim exceptions removed.
- [x] Correctness defects from the Phase 57 review and the test races (CR-01, IN-03, IN-05,
      `cancel_tests`, F-58-03, FIXES-04) — done, Phase 61.
- [ ] The remaining Phase 58 re-home register items (hygiene, gate scripts, semver re-pin,
      base-layer retirement, model-id sweep, docs).
- [ ] Provider completion: PROV-05 OpenAI Responses API, ~~z.ai full config integration~~ (done,
      Phase 65), the reasoning-budget hint.
- [ ] Local embedding adapter from PR #68 behind `local-embeddings`.
- [ ] Maintainer items (R-72, R-73, bare-host coverage walk) and the `v0.12.0` release.

Carried-in open items (tracked, not requirements):

- Pending todos: 45 (12 maintainer-owned — Codecov `CODECOV_TOKEN` R-72, the §11 sign-off boxes
  R-73, the three ungoverned OSV-Scanner alerts, the bare-host coverage walk, the empty
  webhook-secret override, the OpenAI Responses API, and six smaller items), all listed with owner
  and recheck date in STATE.md *Deferred Items*.
- Nyquist validation unreconciled for archived Phases 05-21 (coverage TODO, not a failure);
  `58-VALIDATION.md` `draft` (release phase, no requirement-bearing tasks beyond SHIP-08…10).
- The four `zip 3.0.0` RustSec exceptions (RUSTSEC-2026-0367/0368/0369/0429), re-dated to
  2027-03-31 in Phase 57; the lift waits on the utoipa 6 migration.
- Maintainer statements on the record, not re-provable from the repository: the `sk-proj-…` key
  rotated 2026-11-05 (R-84), no history purge (R-85), the eight F-58-08 CodeQL alerts dismissed on
  the platform.

### Out of Scope

**Audited at the v0.11.1 close (2026-11-07).** Every item below was re-read; none is reopened and
none is deleted. The v0.11.1 milestone's own exclusions held as written: no new port, adapter or
HTTP route shipped (the tenant fixes were additive and `v0.11.1` stayed a patch, 223 semver checks
per crate at patch with 0 failures); stubs were fenced, not finished (the twenty storage stubs are
typed refusals, the base-layer items carry rustdoc saying they are unfinished and a dated review);
the ADR-0057 check-only contracts (rows 64/65/66), the OBS-05 overhead waiver (rows 35/61), the
aggregate HTTP spend route (G1), the `TokenUsage.total_tokens` rule (D-02) and the FUT register
were not touched. Two exclusions were tightened by the milestone's own decisions rather than
reversed: `LlmRequest` built directly still gets omit-plus-`warn!` (B8, unchanged); and FIXES-04
joined the deferred list by decision because the additive shape does not exist at patch level —
it is a next-minor item, not an exclusion. The Snyk, CodeQL-advisory-only and no-Rust-SAST positions
below still describe the shipped posture (CodeQL's eight F-58-08 `rust/cleartext-logging` alerts on
the release head were all false positives on triage, which is the measured FP cost those positions
predicted).

**Audited at the v0.11.0 close (2026-10-27).** Every item below was re-read. Two positions the
v0.11.0 milestone itself overturned are amended in place rather than deleted (the record stays
readable): "Building the Treasurer in this line" and the §8 non-goals bullet's "currency cost
accounting, rate-limit pacing" — the Treasurer, currency pricing (FUT-08), rate pacing (FUT-09)
and RustFS (FUT-10) shipped in v0.11.0, so those three FUT ids are closed and the remaining
v2 list is FUT-01…07, FUT-11…13. X-03's clean-break pattern was applied twice more under its own
dated supersession (ADR-0059 for Phase 44, ADR-0060 for Phase 48) and once as a registered break
without an ADR (the Phase 50.1 `*Config::new` harmonisation, owner decision 2026-10-18); the rule
that a future milestone records its own supersession still holds. Everything else below still
describes a shipped or superseded corpus position; nothing is reopened. New positions the v0.11.0
milestone settled: a bundled or default price table (never — operator config only); exact
pre-flight cost prediction (never — settle after the fact); billing or payment (FUT-04);
retroactive allowance enforcement on historical runs; reworking or renaming `TokenBudget` /
`TokenCounterPort` / `TokenUsage` / `max_tokens` or any Commissary work (the two-officer model,
ADR-0049/0050); and `Treasurer` as a word outside the framework vocabulary (the downstream
`GarrisonTreasury` guardrail). The full table is in `milestones/v0.11.0-REQUIREMENTS.md`.

**Audited at the v0.10.0 close (2026-09-23).** The ingest-era items below were re-read; their
reasoning still holds (all describe shipped or superseded corpus positions) and none is reopened.
Three positions the v0.10.0 milestone itself settled are added:

- **Removing public API before v0.11.0 (corpus rule X-03) — superseded for Phases 31-33 only** by
  ADR-0051's clean-break policy; every break carries a `MIGRATION.md` §9.2 row and a
  `cargo semver-checks` allowlist row. X-03 otherwise still governs — a future milestone that wants
  further removals records its own supersession, it does not inherit this one. Phase 44 records its own supersession, ADR-0059, scoped to Phase 44 only (the legacy Battalion error/retry/timeout surfaces and the stringly LLM variant). Phase 48 records its own supersession, ADR-0060, scoped to Phase 48 only (the base entity wrapper rename, the version-family rename and the citadel placeholder unification; the five unused base items are retained pending review, not removed).
- **Building the Treasurer in this line** — reserved by ADR-0050 for Milestone 14; the
  `cost_estimate` rustdoc reservation and the downstream guardrail are the only in-tree traces. *(Overturned by the v0.11.0 milestone, 2026-10-27: the Treasurer shipped as Phases 38-43 under ADR-0052…0058; ADR-0050's reservation is discharged, the `GarrisonTreasury` guardrail still holds.)*
- **Porting the engine to other languages, hand-polished SDKs, a graphical studio, HA storage
  replication, billing, multi-tenant RBAC, automatic Vault write policies, LLM-as-judge scoring,
  currency cost accounting, rate-limit pacing** — the corpus's own §8 non-goals, tracked as
  FUT-01 … FUT-10 in the archived requirements, not as roadmap phases. *(Amended at the v0.11.0 close: currency cost accounting (FUT-08), rate-limit pacing (FUT-09) and RustFS (FUT-10) shipped in v0.11.0; FUT-01…07 remain out of scope, and FUT-11…13 were added by the v0.11.0 requirements.)*

- **Re-planning shipped Milestone 9-12 work** — the whole Milestone 9 orchestrator subsystem, the
  whole Milestone 10 tooling set, the mdbook and the whole Milestone 12 web API are **verified
  shipped against the tree** (37 rows). Phase 13 records them; no phase rebuilds them.
- **Treating Milestone 12's three open checkboxes or project-management's one as work** — the
  former are Task 0.0 feature-branch scaffolding while the Epic 5 code ships; the latter is a
  `- [ ] 1.1 Create template` formatting example inside a template file.
- **Re-ingesting `REQ-master-plan-epics-11-18` as new scope** — it is the *origin* document for
  Epics 11-18 (dated 2026-01-29), every one of which was ingested in run 2 and most of which are
  verified shipped. Its value is provenance, not scope.
- **Milestone 12's explicit non-goals** — hot-reloading `config.yml`, terminating TLS in
  `paladin-server` (a proxy/ingress concern), fine-grained scopes beyond `allowed_roles` plus the
  admin gate, and encrypting configuration at rest ("secrets management is the operator's
  responsibility, as with LLM keys").
- **Rewriting the 35 mdbook appendix files** — Milestone 11 Epic 3 non-goal. **One exception is
  under decision**: `design-and-architecture.md`, whose relocation into that exempt chapter is
  precisely why its gap survived (DOCS-02).
- **Benchmark regression *detection* (`critcmp`, `github-action-benchmark`)** — a Deferred-QA
  Epic 25 non-goal. Note the inversion: it already ships as `benchmark-regression-signal` from
  Milestone 7 Epic 3, while the `bench-check` compile prerequisite does not (PIPE-01).
- **Implementing the 14 requirements that shipped code superseded by outcome** — actix-web in
  `paladin-web`, the `storage-sqlite` flag, the per-crate ordered publish dry run, the `ml` feature
  gate, the Milestone 8 Epic 3 no-extraction mandate, the 160-file facade target (the tree reads
  136), and the root-path `STABLE_API.md` and `docs/*.md` deliverables the Milestone 11 overhaul
  relocated. Recording them is HARD-01; implementing them would undo shipped work.
- **Building `paladin-arsenal`, `paladin-sanctum` or `paladin-ml`** — none exists. The first two
  are named only by a superseded disposition record that contradicts its own governing PRD
  (FACADE-04 triages the list); the third is a *placement condition* on reintroducing a removed
  feature (FACADE-03), not a deliverable.
- **Treating any `v0.1.0-rc.1` artefact as current state** — the published-crate list, the docs.rs
  verification and the GO sign-off all describe `0.1.0`. HARD-03 records the trajectory as history.
- **Re-planning shipped work** — Milestone 1 is 98% checked, Milestones 2-3 are shipped wholesale,
  and Milestones 4-6 are verified shipped against the tree. Anything already satisfied by code is
  recorded in a ledger, not re-planned as a phase. That explicitly includes the entire workspace
  decomposition and all four Milestone 6 relocations.
- **Converting open checkbox counts into requirements** — 542 items are unchecked, and the two
  largest blocks (Conclave 129, Sanctum 111) are verified shipped. Verification precedes planning.
- **Picking winners among the 30 competing variant groups (69 warnings)** — recording answers is in scope;
  choosing inside an ingest artefact is not. Explicitly requested: variants are expected and
  settling past disagreements is not the goal of this ingest. Where shipped code settles a variant,
  that is recorded as a **fact about the tree** at the top of the precedence order, not as a
  decision taken in a planning file.
- **Promoting the two ADR candidates into locked decisions** — doing so requires re-tagging the
  source documents via `--manifest` and re-running ingest, not an edit here. See Key Decisions.
  (**Corrected by Phase 12 (plan 12-03), dated 2026-08-09, citing `.planning/decisions/PROMOTION.md`
  §Part A and `.planning/decisions/0036-audit-suppression-single-source-topology.md` (ADR-0036):**
  the `--manifest` requirement is superseded — `PROMOTION.md` §Part A states promotion is now an
  ordinary write to a directory plus a table row, since ADRs live in `.planning/decisions/` as their
  own document class, independent of the ingest manifest, and top the precedence order. Both counts
  above are stale: this is no longer "the two ADR candidates," and the promotion this bullet declared
  out of scope has now happened for one of them — candidate 7
  (`Milestone_10/Epic_2/prd-dependency-security-license-compliance.md` FR-1 + §8) is closed by
  ADR-0036, `Accepted`, `conforms`. See the `## Key Decisions` row plan 12-04 adds.)
- **Building `STABLE_API.md`, `docs/FEATURE_FLAGS.md`, `docs/MIGRATION.md` or
  `docs/CONFIGURATION.md`** — absent from the paths six run-3 documents name, but shipping as
  mdbook chapters under `docs/src/`. Recording the relocation is ARCH-05.
- **Migrating between the two shipped vision port surfaces** — both ship deliberately;
  `code-verification.md` says confirm intent before planning a migration.
- **Decomposing the three oversized service files** (2,757 / 2,294 / 1,840 lines) — real tech
  debt, but no ingested requirement demands it. Tracked as v2.
- **Clone/lock-contention performance work** — the 383 `.clone()` calls and the 9 orchestrator
  locks are flagged in `codebase/CONCERNS.md`, but optimizing before Phase 3 restores
  benchmark baselines would be guesswork. Tracked as v2.

## Context

**Current state stamp (v0.11.1 close, 2026-11-07):** 7 shipped planning milestones (v0.7.1,
v0.8.0, v0.9.0, v0.10.0 — released as `0.10.1` — v0.11.0 and v0.11.1, on top of the twelve
historical ones), 62 phases / 701 plans completed, ~422k lines across the first-party `.rs` files
under `crates/` and `src/` (tests, fixtures and generated conformance cases included), twelve
publishable crates at `0.11.1`, toolchain pinned 1.97.1, MSRV 1.88. Quality: CI line coverage
92.86 % on the release PR head (floor 82 %; local devcontainer walk 92.79 % on the D-17 rule, the
bare-host path unwalked), `make test` 5593/0 on the Phase 57 head with the full workspace and MSRV
legs CI-attributed at the re-seal, `make security` green with four `zip` RustSec advisories as
dated exceptions (2027-03-31), one new ADR (0063, `conforms`) and three amended in place
(0033, 0056, 0058), `WINDOWS.md` `open_count: 0` / 108 rows (55 fixed, 53 waived), review register
51 findings / 0 open, rustdoc 0 diagnostics under both ADR-0033 bars with no crate-level
suppression, `cargo clippy --tests -D warnings` clean on `paladin-llm` across 13 feature
combinations. Runtime posture: everything v0.11.0 had, with tenant isolation extended to threads,
forks, cancels and job reads (thread owner = earliest attributed run), boot refusals for `${VAR}`
API keys, invalid configuration and an unattached Treasurer, credential-free startup log and config
`Debug`, secrets excluded from config `Serialize`, an unpriced agent-kind run halting resumably,
and no reachable stub panic in a published crate. Release posture: two consecutive one-tag
twelve-crate releases; semver at patch against the published baseline, allowlist, dry-run,
end-to-end, version-string, model-id and stub-panic gates all before merge; the release body
fitted, not capped. Known accepted deviations: tracing overhead +19.36 % / +16.19 % vs the ≤ 3 %
bar (row 61, waived at two closes); HTTP spend is per-run only (G1); Anthropic `Budget(n)`
override-only and Gemini 2.5 `Unmeasured` (REASON-06); the fence-marker TTL cap's 28-minute
residual (EA-57-20); DNS-rebinding pinning not implemented (FUT-13). Open debt is the 45 pending
todos (41 with `recheck_by: 2026-11-09`), none a verification gap.

**Current state stamp (v0.11.0 close, 2026-10-27):** 6 shipped planning milestones (v0.7.1,
v0.8.0, v0.9.0, v0.10.0 — released as `0.10.1` — and v0.11.0, on top of the twelve historical
ones), 55 phases / 617 plans completed, ~410k lines across 654 first-party `.rs` files under
`crates/` and `src/` (tests, fixtures and generated conformance cases included), twelve publishable
crates at `0.11.0`, toolchain pinned 1.97.1, MSRV 1.88. Quality: CI line coverage 92.74 % on the
release merge commit (floor 82 %; the sandbox cannot run the full workspace suite, so test totals
are CI-attributed), `make security` green with three `zip` RustSec advisories as dated exceptions,
eleven new ADRs (0052-0062, all `conforms`), `WINDOWS.md` `open_count: 13` / `waived_count: 39`
with every open row owned in the audit. Runtime posture: everything v0.10.0 had, plus an
output-side Treasurer (exact pricing, durable attributed ledger, admission refusal, resumable
mid-run halt), Cadence pacing in-process and through Redis, nine configuration-swappable LLM
providers with a dated per-model profile registry and exact-or-refuse reasoning effort, the
`Entity<T>` base wrapper, Aegis-only Battalion fault handling, and RustFS as the reference object
store. Release posture: one tag, twelve crates, no patch needed; the release-body size cap and the
tokio advisory were caught offline before the tag. Known accepted deviations: tracing overhead
+19.36 % / +16.19 % vs the ≤ 3 % bar (row 61 waived); HTTP spend is per-run only (G1);
`/v1/threads/*` untenanted (row 58); Anthropic `Budget(n)` override-only and Gemini 2.5
`Unmeasured` (REASON-06).

**Current state stamp (v0.10.0 close, 2026-09-23):** 5 shipped planning milestones (v0.7.1,
v0.8.0, v0.9.0, v0.10.0 — released as `0.10.1` — on top of the twelve historical ones), 40 phases /
443 plans completed, ~292k lines across 600 first-party `.rs` files under `crates/` and `src/`
(tests included), twelve publishable crates at `0.10.1`, toolchain pinned 1.97.1, MSRV 1.88
measured. Quality: 3,708 workspace tests, CI line coverage 90.44 % (floor 82 %), `cargo doc` zero
warnings under both ADR-0033 bars, 101/101 public-API doctests, `WINDOWS.md` `open_count: 0`.
Runtime posture: durable superstep engine with checkpoint/resume, HITL pause, per-node fault
tolerance, background-run platform API, trace stream + `paladin-eval`, lossless token accounting.
Release posture unchanged from v0.9.0 (OIDC-only publishing, gated + idempotent pipeline) plus an
offline publish-order gate learned from the `v0.10.0` partial publish. Known accepted deviation:
tracing overhead +19.36 %/+16.19 % vs the ≤ 3 % PRD bar after the Phase 45 fixes (accepted-pending the maintainer at Phase 45 UAT, `WINDOWS.md` row 61; Phase 28 measured +22 %/+18 %, D-16).

**Current state stamp (v0.9.0 close, 2026-09-01):** 4 shipped planning milestones (v0.7.1,
v0.8.0, v0.9.0 on top of the twelve historical ones), 21 phases / 212 plans completed, ~142k
lines of Rust across 385 first-party `.rs` files, eleven publishable crates. Supply-chain
posture: no long-lived publish credential, OIDC-only publishing, gated + idempotent + rehearsed
release pipeline, advisory-only CodeQL with the manual credential review as primary control.

**THE SINGLE MOST IMPORTANT FACT ABOUT THIS CORPUS: nothing in it is locked.** Across all **263**
documents — five ingest runs, twelve milestones, 554 requirements, eighteen months of planning —
there are **zero ADR-typed and zero SPEC-typed documents.** Not one. **Every technical decision in
twelve milestones sits at PRD or DOC precedence and is auto-overridable by any document that
arrives later.**

That is not an artefact of the classifier: every one of the 199 classifications carried
`manifest_override: true` and `confidence: high`, and no document anywhere carried `locked: true`.
It has three consequences worth stating plainly:

1. **No LOCKED-vs-LOCKED contradiction was ever possible**, in any run. That is why the corpus has
   0 blockers across five runs despite 69 competing variants — there was never a pair of protected
   positions that could collide.
2. **Mechanical precedence has already produced at least one architecturally wrong answer.** The
   corpus's only Approved-status decision record is manifest-typed DOC, so a PRD published two days
   later outranks it — and that PRD's rule would pull `PaladinResult`, `StopReason` and `TokenUsage`
   back out of `paladin-core` and reintroduce the exact upward dependency the decision removed
   (ARCH-03(c), variant group 19).
3. **The project's real arbiter is the shipped tree, by necessity rather than by preference.**
   Precedence here runs **ADR → shipped tree → `.planning/codebase/` map →
   `intel/code-verification.md` → PRD → DOC → task-list checkbox**, and checkbox state sits last
   because five runs found it wrong in both directions.

**Eleven ADR candidates have accumulated, and none is promoted.** Promoting any requires re-tagging
its source via `--manifest` and re-running ingest — entering one in Key Decisions would fabricate
authority the corpus does not contain. In rough order of consequence:

(**Corrected by Phase 12 (plan 12-03), dated 2026-08-09, citing `.planning/decisions/PROMOTION.md`
§Part A and ADR-0016, ADR-0021, ADR-0024, ADR-0025, ADR-0036:** all three claims in this passage are
stale. **Not "none is promoted":** four of the eleven are now promoted — candidate 1 by ADR-0016,
candidate 2 by ADR-0021, candidate 3 by ADR-0024, candidate 5 by ADR-0025 — and this phase adds a
fifth: candidate 7, item 2 below, is closed by ADR-0036. **The `--manifest`/re-ingest requirement is
superseded:** `PROMOTION.md` §Part A states promotion is now an ordinary write to a directory plus a
table row, since ADRs live in `.planning/decisions/` as their own document class, independent of
the ingest manifest, and top the precedence order. **Item 2's "Currently violated in the tree" is
no longer true:** ADR-0036's `## Code Conformance` section carries the `conforms` verdict and the
measurement establishing it, not restated here.)

1. **`Milestone_7/Epic_4/rustsec-remediation-plan.md`** (run 4) — a formal risk acceptance with
   **owner Platform Security** and **review/expiry target 2026-09-30**. **The only item in all 263
   documents carrying an expiry date**, and the only candidate where not promoting it has an
   ongoing operational cost.
2. **`Milestone_10/Epic_2/prd-dependency-security-license-compliance.md`** (run 5) — the
   audit-suppression single-source invariant, FR-1 + §8. **Currently violated in the tree.**
   *(1 and 2 are the same subject from two milestones. Promoting them together would turn the
   run-5 supply-chain finding from an observation into a gate — SUPPLY-03.)*
3. **`Milestone_5/Epic_1/decisions/battalion-result-upward-dependency-decision.md`** (run 3) — the
   only decision/options pair in all 263 documents, with `Status: Approved`,
   `Decision Date: 2026-05-13`, `Chosen Option: Option A`, a Rationale, a Rejected Options section
   and an implementation checklist. Shipped code implements it, and a PRD outranks it.
4. **`Milestone_9/Epic_5/prd-user-admin-system-completion.md` §6.1** (run 5) — the opaque-bearer-token
   decision, with rationale, a rejected alternative and a recorded trade-off. **The only decision in
   the corpus that a later milestone contradicts in prose while silently preserving in code**
   (WEB-01).
5. **`Milestone_9/Epic_4/prd-agent-orchestrator-bridge.md` §6.1** (run 5) — the cleanest ADR-shaped
   section anywhere: a four-criterion comparison table, a `(CHOSEN)` column header, an explicit
   decision, and the rejected option preserved as a future non-breaking enhancement.
6. **`Milestone_7/Epic_1/cost-benefit-assessment.md`** (run 4) — a go/defer record with a
   "Self-Approval (Task 1.6)" block, a named approver and an approval date; its governing PRD calls
   it "the authoritative source of record for *why* a decision was made".
7. **`Milestone_7/Epic_4/license-compatibility-decision-checklist.md`** (run 4) — a licensing policy
   with approver `DF3NDR`, approval date 2026-05-28 and a 551-package inventory. Contradicted by
   the shipped manifests → SEC-02.
8. **`Milestone_8/facade-cleanup-RECONCILIATION-2026-06-04.md`** (run 4) — an explicit supersession
   notice carrying `Supersedes (corrects):` two named documents, which then resolved all six of its
   own listed open decisions **in execution rather than by a recorded decision**.
9. **`Epic_17.5/epic17-5.md`** (run 2) — the CLI belongs in `src/application/cli` because "CLI is an
   input adapter in the application layer, not infrastructure". Already applied in code, also
   outranked by a PRD that says otherwise.
10-11. Two further run-5 candidates of lower consequence, listed in `intel/decisions.md`.

**Where the code actually is.** The committed codebase map (`.planning/codebase/`, refreshed
2026-07-30) plus `.planning/intel/code-verification.md` are authoritative on current state, and
both are *ahead of* the ingested documents in several places:

- MCP is implemented on the official `rmcp` SDK (2.1.0 until Phase 60, 3.12.x since) with STDIO and **Streamable-HTTP**
  transports — the Milestone-1 PRD specified a hand-rolled client with an **SSE** transport.
- Herald is already wired into `PaladinExecutionService` (`with_herald`, used in the execution
  path) and `chain_of_command_service.rs` exists — both were listed as incomplete in the
  January task lists. **The task lists are a point-in-time snapshot; the code is the arbiter.**
- Epic 9 declared "no REPL or interactive shell" a non-goal; an interactive REPL now ships. A
  documented non-goal has already been superseded by later work — which is exactly why nothing in
  this file is treated as locked.
- Conclave, Council, Grove, the Maneuver Flow DSL, Sentinel vision and the Qdrant Sanctum adapter
  are all **verified shipped** despite documents that variously declare them deferred, unstarted,
  or scheduled for Milestone 4.

**Milestones 4-6 restructured everything Milestones 1-3 built — and it is all in the tree.**
Ingest run 3 is the first run where documents and code mostly *agree*. Verified directly:
`[workspace] members = [".", "crates/*"]` in the root `Cargo.toml`; `src/application/ports/` gone
entirely (full deletion, not a shim); `application_settings.rs` gone, replaced by
`src/config/{agents,arsenal,citadel,env_utils,file_storage,herald,notifications,queue,scheduler,settings,web_server}.rs`
plus `crates/paladin-memory/src/config/` and `crates/paladin-llm/src/config/`;
`src/application/use_cases/` gone entirely, with the orchestrators under
`src/application/services/`; `crates/paladin-battalion/src/maneuver/` holding the whole Flow DSL;
`src/infrastructure/resilience/circuit_breaker.rs`; `src/prelude.rs`; and the `crate-isolation`
job at `ci.yml:228`. **Relocation is not contradiction** — the supersession chains are recorded in
`REQUIREMENTS.md`.

**Five documented positions are contradicted by shipped code and must not be applied literally.**
`vision` gating `chacha20poly1305` and `zeroize` (shipped `vision = []` gates nothing; the two
crates serve user auth and Citadel encryption, so gating them would break
`cargo build --no-default-features` — the epic's own dependency-matrix audit said so and the PRD
was wrong); the MCP transport feature flags (none exist; the PRD's dated elimination note is what
shipped); `web-server` gating `actix-web` (shipped as axum only); a `paladin-cli` workspace crate
(never built — the CLI is a feature plus a binary target); and `src/application/use_cases/` as the
orchestration home (shipped under `src/application/services/`). Correcting these at source is
ARCH-05.

**Run 3 is the first run where a checkbox count proved trustworthy — and the first where one
overstated completion.** Milestone 4's 20 open items are real: `grep -rn '#\[deprecated' src crates`
returns 0, and `DEPRECATIONS.md` agrees. Milestone 6's 0 open items are real: all four relocations
are complete. But Milestone 4 Epic 3's task list is fully checked while three CLI-only
dependencies remain unconditional. The lesson is not "checkboxes understate" — it is
**"verify each count against the tree"**.

**Five verified open defects, all small.** The `api-surface` CI job fails on every run because
`ci.yml:171,181,186` and both scripts point at `project/current-exports.txt` while the file lives
at `.project/current-exports.txt` after commit `928c6d5` — so the project's only automated
public-API guard has been inert. Zero `#[deprecated]` annotations exist against Milestone 4 Epic 2
FR-8. `paladin-ports` sets `[lib] doctest = false` deferring the fix to an unwritten "Task 7.0",
and CI excludes the crate from `--doc`. Three CLI-only dependencies still compile into library
builds. Three `TokenUsage` structs ship where the decision record names one. These are Phase 8.

**The corpus now has a second ADR candidate, and it is stronger than the first.**
`Milestone_5/Epic_1/decisions/battalion-result-upward-dependency-decision.md` carries
`Status: Approved`, `Decision Date: 2026-05-13`, `Chosen Option: Option A`, a Rationale, a Rejected
Options section and an implementation checklist, with a full three-option trade-off analysis in its
`-options.md` sibling. It is the only decision/options pair in all 263 documents. It is
nevertheless manifest-typed **DOC**, so it sits at the lowest precedence tier and a PRD published
two days later contradicts it — which means mechanical precedence would pull `PaladinResult`,
`StopReason` and `TokenUsage` back out of `paladin-core` and reintroduce the exact upward
dependency the decision removed. **Two caveats on the record, both important:** it settles the
*location* of five value/error types and nothing else, and despite its filename it **never
mentions `BattalionResult`** — the run-1 `BattalionResult` variant is closed by shipped code, not
by this document.

**Two run-1/run-2 questions were closed by run-3 code verification.** `BattalionResult`'s field set
resolves to a merged superset at `battalion/mod.rs:549` that satisfies all three consumers, so
RECON-03 became a recording task and GAP-07 lost its code change. `BattalionConfig` resolves to the
Epic 4 form exactly, and `CommanderConfig` — the third claimed owner of `metadata_output_dir` —
does not exist anywhere in the tree. The competing `ErrorStrategy` variant sets turned out to be
two distinct enums in two different crates, which Milestone 6 physically separated.

**Milestone 7-8 is the first block where a document audits itself against the tree — and it is the
most reliable thing in the corpus.** `facade-cleanup-RECONCILIATION-2026-06-04.md` re-audited `src/`
file by file, found that the Epic 1 audit and the Epic 3 disposition record had described ~4,400 LOC
of *orphaned, uncompiled duplicate files* as "active bridges that stay" ("they are not bridges; they
are dead corpses left behind when the real code was copied into leaf crates"), and then executed in
fifteen commits the relocations Epic 3 had deferred to Milestone 9 — creating `paladin-herald`
inside an Epic whose §5 non-goals state "No new crates created. `paladin-herald`, `paladin-ml`, etc.
are not in scope". Its verification method is stated and reproducible, and the tree confirms every
target. **Three of its in-execution corrections matter more than the deletions**: `paladin_registry.rs`
was *not* a duplicate (the facade's 418-LOC impl was richer than battalion's 67-LOC `pub(crate)`
copy, so the richer one was consolidated *into* battalion); `sqlite_*_repository.rs` were *not*
redundant (they were the active default-build impl, resolved by making `paladin-storage`
non-optional); everything else genuinely was orphaned. **Recording this as the authoritative account
of Milestone 8 is HARD-02** — and the reason the earlier "9 crates" figure was wrong.

**Two Milestone 8 epics are complete despite their own records saying otherwise.** Epic 6 is filed
"Not verified; low priority" by the reconciliation and omitted from `deferred-items.md`, yet
`crates/paladin-content/src/services/` ships, `lib.rs` declares `pub mod services;`, and a
workspace-wide grep for `use_cases` returns zero. Epic 3 is filed "PUNTED" and is complete in
substance. Both of Milestone 8's three open checkboxes are contradicted by code — the same pattern
runs 1-2 found for Conclave and Sanctum.

**The security gates do not hold, and one of them has a deadline.** Four surfaces encode four
different RustSec exception sets: `rustsec-remediation-plan.md` formally risk-accepts **two**
advisories with owner Platform Security and **review/expiry target 2026-09-30**; `.cargo/audit.toml`
suppresses **five**; `deny.toml` suppresses **fifteen** while its own header claims to mirror
`audit.toml` and instructs "keep these two files in sync"; and `ci.yml` runs **two independent
`cargo audit` jobs** — a bare one at `:77` reading `audit.toml`'s five, and one at `:406` passing
the original two inline. Thirteen of `deny.toml`'s fifteen have no entry in the formal
risk-acceptance register; they carry inline one-line reasoning but no owner and no expiry, against
acceptance criteria that require both. Both `cargo audit` and `cargo deny` gate CI. **2026-09-30 is
the only date anywhere in the 153-document corpus**, and nothing in `.planning/` other than SEC-01
surfaces it.

**Four small verified defects sit alongside those gates.** `paladin-herald` has a `README.md` but no
`CHANGELOG.md`, against a criterion the Epic 4 completion summary records as Met (the crate was
created after Epic 4 closed). `Dockerfile.chef` enumerates nine crate manifests in its planner stage
and omits the tenth, so the cache-tightness FR-01 exists to deliver is not achieved for herald. The
`api-surface` baseline path is unchanged since run 3 — and is now **written into a run-4
requirement**, M8 Epic 7 FR-10, so DEBT-01 must fix the requirement as well as the tooling.
`paladin-ports` doctests remain disabled behind the same unwritten "Task 7.0".

**Two architecture questions are worth surfacing rather than assuming.** The extracted-crate
dependency rule is stated absolutely — "No extracted crate may depend on another extracted crate" —
and violated exactly once, by `paladin-content`'s optional `paladin-llm` edge, which the same PRD's
own complexity assessment anticipated without amending the rule (HARD-05). And `pdf = []` in
`paladin-content` gates no dependency while the facade's `content-processing` omits it entirely —
yet `.cargo/audit.toml` suppresses an advisory on the stated grounds that `pdf-extract` *is* in the
graph (HARD-06). The second blocks an honest reconciliation of the first set of advisories.

**The version trajectory is history, and must not be mistaken for state.** Milestone 7 Epic 4 cut
**`v0.1.0-rc.1`** at commit `a9530fc` on 2026-05-28 — all ten crates published at `0.1.0`, every
release gate PASS, a GO sign-off, docs.rs verification for all ten, and an external smoke project
compiling against `paladin-ai = "0.1.0"`. Its own PRD had targeted lockstep `0.2.0`. Milestone 8
targeted v0.2.0; its Epic 7, written 2026-06-06, targets "post-v0.5.1", so v0.3.0 through v0.5.1 all
shipped in between. The tree is at `0.6.0` on `release/v0.7.0` with latest tag `v0.5.1`. HARD-03
records the trajectory; REL-01 converges the three-way disagreement and must not converge on an rc.1
figure.

**The trustworthy remaining-work signal is the deferred registers, not checkbox arithmetic.**
`deferred-items.md` (D1-D5) and `deferred-features.md` (the `paladin user` CLI surface and the
TensorFlow adapter) are verified exact against the tree — D5's claim of 17
`println!`/`eprintln!`/`dbg!` occurrences across 6 files matches to the occurrence, and `src/core/`'s
six files, the three mis-layered manager services and both feature removals all check out. The
`deferred-features.md` TensorFlow entry carries the load-bearing constraint: any future ML adapter
must live in a dedicated `paladin-ml` **leaf crate**, never the facade — the surviving half of the
non-goal that `paladin-herald` overrode.

**The precedence order this project uses**, most authoritative first:
**ADR → shipped tree → `.planning/codebase/` map → `intel/code-verification.md` → PRD → DOC →
task-list checkbox.** Three ingest runs have now found checkbox state wrong in both directions, so
it sits last by evidence rather than by preference. An ADR that contradicts shipped code is an
instruction to change the code, not a description of it — that is why every ADR must carry a
`Code conformance` field (`conforms` or `must change`, naming the executing requirement in the
latter case): "authoritative" and "already true" are not the same claim, and the field is what
keeps them from being confused (D-02, D-03; see `.planning/decisions/`).

**Two coexisting vision surfaces, on purpose.** Epic 13's `VisionCapableLlm` lineage
(`crates/paladin-ports/src/output/vision_llm_port.rs`, reached via
`PaladinBuilder::enable_vision`) and Epic 20's `VisionPort` lineage (`vision_port.rs`, reached via
`PaladinExecutionService::execute_with_vision`) both ship. The ingest report preserved these as
competing variants; `code-verification.md` overrides that — they are two coexisting ports, not an
unresolved contradiction. Confirm intent before planning any migration (VERIFY-04).

**One documentation defect is propagating through the corpus.**
`RELEASE_NOTES_MILESTONE_3.md` numbers Milestone 3 Epics 19-23 as Conclave / Council / Grove /
Maneuver / Commander Enhancement. Those four patterns are Milestone **2** features (Epics 15, 16,
16, 17), all verified shipped. The Milestone 3 plan, all six epic definitions, every PRD and every
task list instead use 19 = Herald consolidation, 20 = Vision, 21 = Autonomous, 22 = Battalion
hardening, 23 = CLI/Config, 24 = Test hardening. **The plan/epic-definition numbering is
authoritative** (8 of 9 documents plus all task lists) and is the only mapping used in
`ROADMAP.md` and `REQUIREMENTS.md`. Four further documents mislabel epic numbers in
cross-references. Fixing this at the source is VERIFY-03.

**Measured quality state.** Milestone 1 (Epic 10 Task 6.0, 2026-01-27): 1,091 tests passing / 0
failures (706 unit, 385 integration, 133 doc); `cargo fmt --check` clean; `cargo clippy -- -D
warnings` at 0 warnings after fixing 102 across 48 files; unit coverage 60.88%, integration 67.79%;
2 medium transitive advisories; 22/22 examples compiling; Docker image 112 MB built in 5m31s; all
benchmarks disabled. (**Provenance note added by Phase 4, dated 2026-08-03, citing
`04-release-measurement.md`**: this "22/22 examples compiling" line is the historical origin of
the "22 examples" figure restated elsewhere in this document, in `ROADMAP.md` and in
`REQUIREMENTS.md` — all four of those restatements are amended at source with the same date. This
line itself is **not** corrected: it is Milestone 1's own dated measurement of the tree as it
existed on 2026-01-27, and a historical measurement is not stale merely because the tree has since
grown to 47 example files. Phase 4's re-derivation measures the *current* shipped tree, not this
one.) Milestone 3 release notes report ~78% overall coverage, Battalion
orchestration overhead < 10 ms for 100+ concurrent battalions, Garrison queries < 50 ms on a
1,000-entry store, and Herald formatting at 0.0095 ms for a 10 KB result. Reported test totals
across the corpus (999 → 1,292 → 1,674 → 1,628 → 853) are not monotonic and none is treated as
authoritative.

**Version state is incoherent right now.** Branch `release/v0.7.0`, workspace `Cargo.toml`
version `0.6.0`, latest tag `v0.5.1`. Three different answers to "what version is this".
Phase 4 resolves it.

**Milestone 9-12 landed, and run 5 is the run that found the most genuinely unbuilt work.** Not
because those milestones underdelivered — M9 100%, M10 100%, M11 92.0%, M12 99.0%, all corroborated
or exceeded by the tree — but because run 5 is the first to ingest a register whose work was never
started. **`Deferred-QA-CICD-Completion` Epics 25-27 were verified open item by item**, not
inferred: no `cli-tests` job, no `bench-check` job, no `coverage` job, no `.codecov.yml`, no
Makefile coverage targets, eight deprecated GitHub Actions, an architecture document frozen at
exactly 311 lines, an empty `docs/assets/`, no `docs/DEMOS.md`, and no `tools` field,
`ToolDefinition` or `ToolCall` anywhere in the workspace.

**A completed milestone's own acceptance criterion is false, and the mechanism is known.**
`ci.yml` contains **two jobs with the identical display name `Security Audit`**. The one at
`:60-77` runs a bare `cargo audit` under a comment declaring `.cargo/audit.toml` the single source
of truth — compliant. The one at `:389-406` runs
`cargo audit --ignore RUSTSEC-2023-0071 --ignore RUSTSEC-2025-0111` — covering 2 of the 5
advisories in that file. Since `cargo audit` scans `Cargo.lock` irrespective of feature selection,
**the two jobs are configured to reach different verdicts on the same tree.** The Epic 25 PRD's
Appendix B tabulates the pre-Milestone-10 pipeline as 7 jobs, of which #4 is `security`: Milestone
10 Epic 2 **added** the compliant job without removing its predecessor, and Epic 4's non-goals then
froze the area ("No changes to `deny.toml` or `.cargo/audit.toml`", "No new CI jobs"). Milestone 10
is recorded **100% complete with 0 open checkboxes** and its Epic 2 §8 metric — "no inline
advisory-ignore flags remain in CI" — is false. **The fix is deleting 18 lines** (SUPPLY-01).
(**Corrected by Phase 12 (plan 12-01), dated 2026-08-09, citing `ci.yml:465-482` and commit
`cb75b2b`:** the `:389-406` citation two paragraphs above never held this job — it was re-derived at
`ci.yml:465-482` and deleted by Phase 9's plan 09-06 in commit `cb75b2b`, so the citation was
already stale before Phase 9 touched anything. The job no longer exists and the fix is done — see
SUPPLY-01's "Verified by Phase 12" closure block in `REQUIREMENTS.md`.)

**A run-4 finding is corrected, not extended.** Run 4 recorded `deny.toml` as out of sync with
`.cargo/audit.toml` — mirroring "only the original two" advisories while the three 2026 advisories
were "absent". **That is no longer true and the framing is withdrawn.** Both files carry the same
**five** vulnerability advisories; `deny.toml`'s ten additional entries are *unmaintained /
maintenance-mode* notices, a different advisory class, filed under a header that says so and
explicitly authorised by Milestone 10 Epic 4 FR-1 step 5. **The real gap is narrower: 13 of the 15
suppressions carry documented reasoning but no named owner and no expiry**, against a Milestone 10
Epic 2 origin policy that mandates a single documented exception process — and Epic 2 FR-3's
four-field schema does not require an owner or an expiry either, so the configs are compliant with
their policy and **the policy is the gap.** Separately, the three 2026 *vulnerability* ignores are
authorised by **no** ingested document: FR-3 and §5 name exactly two. SUPPLY-02.

**The agent API is documented as JWT and implemented as opaque tokens.**
> **RESOLVED in Phase 14 (2026-08-12).** The analysis below records the state as found. Phase 14
> renamed the vocabulary to match the mechanism rather than changing the mechanism: see ADR-0040
> (opaque bearer-token mechanism ratified) and ADR-0041 (in-process store, single-replica scope,
> shared store deferred with a named trigger). Open Question 4 is dissolved, not answered.
`grep -rn "jsonwebtoken" Cargo.toml crates/*/Cargo.toml` returns **nothing** — the crate is not a
dependency anywhere in the workspace. The only `AuthPort` implementation is
`src/infrastructure/adapters/auth/in_memory_token_auth_adapter.rs`, Milestone 9 Epic 5's opaque,
in-process, hashed-token store, chosen deliberately with JWT listed as an explicit non-goal. Yet
`crates/paladin-web/src/agent_auth.rs` documents its verifier as JWT throughout — module docs, the
`jwt: Option<Arc<dyn AuthPort>>` field, the "bearer JWT checked first" comment — and Milestone 12
Epic 5's **Open Question 4** ("which concrete `AuthPort` impl does `paladin-server` wire, and what
signing secret/algorithm does it need?") is unanswered *because it is unanswerable for the shipped
adapter*. **This is the only variant in five runs that shipped code cannot settle**: the tree
carries the Milestone 12 *shape* and the Milestone 9 *mechanism* simultaneously (WEB-01).

**And it has an operational edge.** Milestone 9 Epic 5 §6.1 recorded the trade-off in its own
words — "tokens are validated against an in-process store, so a **multi-process deployment would
later need a shared store**" — and Milestone 12 Epic 7 then shipped `k8s/deployment.yaml`, whose
purpose is multi-process serving. **Under more than one replica, a token issued by one pod will not
verify on another.** Neither document references the other, and no requirement in the 263-document
corpus covers the shared store Milestone 9 anticipated. This is a correctness question, not a
scaling optimisation (WEB-02).

**The corpus's largest documentation gap was hidden by a relocation.**
`docs/src/appendix/design-and-architecture.md` is **exactly 311 lines** — the identical figure its
own February 2026 PRD cites as the *pre-rewrite* state. Whole-word case-insensitive counts in that
file: **Commander 0, Council 0, Conclave 0, Grove 0, Maneuver 0, Sanctum 0, Sentinel 0**; zero
```mermaid blocks. All seven subsystems are verified shipped in the tree. Milestone 11 Epic 2's
appendix escape hatch ("docs with no single-chapter home are placed in an `appendix/` chapter
rather than dropped") moved the file, and Milestone 11 Epic 3's non-goals then exempted exactly
that chapter from rewriting ("the 35 appendix files are reference/archive material and are not
rewritten in this Epic"). **The relocation placed the gap into the one chapter nobody was required
to fix, where it has been invisible for two milestones** (DOCS-02).

**One checkbox count out of 542 survives verification.** Five runs establish the pattern
conclusively: counts understated shipped reality (runs 1-2: Conclave 129 open and shipped, Sanctum
111 open and shipped), were accurate once and overstated once (run 3), were contradicted outright
(run 4: Milestone 8's three), and were vacuous or nonexistent (run 5: Milestone 12's three are
Task 0.0 feature-branch scaffolding while the Epic 5 code ships; project-management's one is a
`- [ ] 1.1 Create template` formatting example inside a template file). **Only Milestone 11's 26
content-currency items are genuine** — and even those are "update in-place" tasks against fourteen
files that all exist, so they must be settled by content rather than by presence (DOCS-01).

**Two registers propose incompatible next actions on the same file.** Deferred-QA Epic 28 plans to
*test* `src/core/platform/manager/user_service.rs` to ≥ 80% (488 LOC, ~4.23% coverage, 15-20 h);
Milestone 8's `deferred-items.md` D2 plans to *split* it, because it is mis-layered. Run 4
established `deferred-items.md` as the highest-fidelity document in the corpus, so D2 carries real
weight. Splitting first and testing the resulting units is cheaper, but it changes Epic 28's
estimate and its mock set. **Sequence them deliberately** (FACADE-02 ↔ DEFER-02).

**The third deferred register is materially less reliable than the first two.**
`DEFERRED_COVERAGE.md` and the Deferred-QA PRDs carry a named sign-off ("AI Coding Agent (Epic 24
execution), February 14, 2026") and a "Next Review: Epic 27 or Epic 28 planning" trigger that was
never reached. But **both of its module paths are stale** — one relocated by Milestone 6, one still
present — and **its coverage baselines predate Milestone 9's tests on the same modules**. Treat its
*scope* as real and its *numbers* as needing re-measurement (DEFER-03).

**Nine stale references, unchanged across three ingest runs.** `project/current-exports.txt` was
renamed to `.project/` in commit `928c6d5`. Run 3 found five references (two scripts, three `ci.yml`
lines) and established that `check-api-surface.sh` exits 1 with "No baseline found" when the file
is absent, so the `api-surface` CI job fails on **every** run. Run 4 added a sixth, inside a
requirement. Run 5 adds **four more — all Milestone 12, written in June 2026, months after the
rename.** The newest requirements in the corpus are propagating the defect forward. It is the
longest-lived unfixed defect here and the cheapest to close (DEBT-01).

**Ingest program — COMPLETE.** This planning setup was bootstrapped from `.project/Milestone_1-MVP`
(36 docs) in run **1 of 5**; merged `.project/Milestone_2-Missing_features` +
`.project/Milestone_3-Completion` (45 docs) in run **2**; merged
`.project/Milestone_4-Refactor-Crates-Features` + `.project/Milestone_5-Workspace-Decomposition` +
`.project/Milestone_6-Architectural-Refinements` (32 docs) in run **3**; merged
`.project/Milestone_7-Production-Hardening` +
`.project/Milestone_8-Facade-Cleanup-Shim-Resolution` (40 docs) in run **4**; and merged
`.project/Milestone_9-Classic-Orchestrator-Completion` +
`.project/Milestone_10-CI-Hardening-Release-Automation` +
`.project/Milestone_11-Documentation-Overhaul-Publish` + `.project/Milestone_12-Web-API` +
`.project/Deferred-QA-CICD-Completion` + `.project/project-management` (46 docs) in run **5 of 5 —
the final run**.

**Corpus coverage reconciles exactly.** `.project/` holds **263** `.md` files: **188** prose /
planning documents and **75** `tasks-*.md` checklists. The five runs produced **199** classification
records with 199 distinct source paths and zero duplicates — all 188 prose documents plus 11 task
lists that earlier manifests included. The remaining **64** task lists are covered deterministically
by `intel/task-completion-state.md`, which counts literal GFM checkboxes rather than relying on a
classifier. 188 + 75 = 263 and 188 + 11 = 199. **Every document is covered by one route or the
other.**

Final totals: **263 documents · 75 PRD / 124 DOC / 0 ADR / 0 SPEC · 554 requirements · 103 context
topics · 0 constraints · 0 decisions · 0 locked decisions · 0 blockers · 69 competing variants ·
112 informational entries · 11 ADR candidates · 0 cross-ref cycles in any run.**

**There is no run 6.** This document, `REQUIREMENTS.md` and `ROADMAP.md` remain structured so that a
future ingest from any source **appends** (a new milestone section, continuous phase numbering from
Phase 17) rather than restructures. Note: run-1 text in some files still says "run 1 of 14" — same
run, renumbered program.

**The Milestones 8-11 dependency graph is spent, and run 5 closed it out.**
`Milestones-8-11_Dependency-Graph.md` recorded M8 → M9 as a **hard** dependency ("M9 work should not
begin until M8 Epic 4 is complete"), M8 → M11 hard on path stability with M11 Epics 3-4 waiting on
M9 Epics 1-3, M9 → M11 hard on API stability, and M8 → M10 soft; critical path
M8 → M9 → M11 Epics 3-5 = 11-17 sprints, M10 entirely off it, release gates v0.2.0 / v0.3.0 /
v0.4.0 / v0.5.0. **Run 5 confirms every dependency was honoured and every gate was cut** — M9 100%
at v0.3.0, M10 100% at v0.4.0, M11 92% at v0.5.0, M12 99% at v0.6.0, which is exactly where the
tree sits. Keep its dependency semantics and release-gate criteria as a pattern; the schedule is
history.

**Constraint-shaped material is abundant and entirely untyped — in every run.** Run 3 was the most
constraint-dense set for build-system contracts, dependency layering and module boundaries; **run 5
is the most api-contract-dense**, being the first with a genuine HTTP surface carrying status
codes, headers, envelopes, security schemes and a machine-checked specification. Yet **0 SPEC-typed
documents exist anywhere**, so all of it lives as PRD acceptance criteria. `intel/constraints.md`
inventories what would bind if the carriers were re-tagged. The strongest candidates across the
corpus:

- the **`paladin-web` dependency-flow invariant** (run 5) — stated three times across two Epics
  with a mechanical verification command, `cargo tree -p paladin-web` must show no facade
  dependency;
- the **audit-suppression single-source invariant** (run 5) — the one constraint in the corpus the
  tree actively violates (SUPPLY-01);
- the **authentication / authorization / fail-closed / redaction contract** (run 5 M12 Epic 5 §4);
- the **crate dependency-direction invariant** (run 4) — currently violated once by
  `paladin-content → paladin-llm`;
- the **RustSec exception list with its expiry** (run 4);
- the **three dependency allowlists** and the **`config.yml` deserialization contract** (run 3) —
  both already contradicted by shipped code.

## Constraints

- **Tech stack**: Rust workspace (eleven library crates — the ten below plus `paladin-eval`,
  added in v0.10.0 — a `doc-examples` crate and the root `paladin-ai` facade; twelve publishable
  packages), Tokio async throughout, Serde, SQLx, `thiserror` — pinned toolchain
  `rust-toolchain.toml` at 1.97.1, MSRV 1.88 single-sourced in `workspace.package.rust-version`
  and enforced by the `msrv` CI job (v0.10.0, Phase 22.1). Not negotiable; the entire public surface is Rust traits.
  Shared dependency versions are pinned once in `[workspace.dependencies]` and referenced with
  `{ workspace = true }`.
- **Feature-gating is the compile-time contract**: `default = ["llm-openai"]`; per-provider
  `llm-openai` / `llm-anthropic` / `llm-deepseek` / `llm-all`; subsystem flags
  `content-processing`, `web-server` (axum), `notifications`, `vision`; storage flags `qdrant`
  (qdrant-client 1.14), `redis-queue`, `s3-storage`, `storage-mysql`, `openai-embeddings`; test
  flags `integration-tests`, `live-api-tests`; a `cli` flag that must never reach `default`; and a
  `full` convenience flag. `LlmPort` always compiles — only concrete adapters are gated.
  Unavailable adapters must fail at **compile time**, never at runtime, and `#[allow(dead_code)]`
  must not be used to paper over a `cfg` gate. Arsenal and its MCP transports are deliberately
  **not** feature-gated.
- **Dependency allowlists per crate are the enforcement mechanism for hexagonal purity** — and
  they are currently stale: `paladin-core` declares an "exhaustive" six and ships fourteen;
  `paladin-ports` declares seven and ships ten. The substantive invariant still holds (no LLM SDK,
  database driver, HTTP framework or object-storage client below the adapter layer). Reconciling
  the text with the tree is ARCH-03(b).
- **Architecture**: Hexagonal, dependencies flow inward only (core → nothing; ports → core;
  adapters → core + ports). Bypassing a port to import an adapter directly is an anti-pattern
  the codebase map calls out by name. The CLI is an **input adapter in the application layer**
  (`src/application/cli/`), not infrastructure — see the ADR-candidate note in Context.
- **Ubiquitous language**: Medieval military terms (Paladin, Battalion, Formation, Phalanx,
  Campaign, Chain of Command, Conclave, Council, Grove, Maneuver, Commander, Garrison, Arsenal,
  Armament, Citadel, Herald, Armory, Sanctum, Sentinel, Quest, Commissary) are mandatory in code,
  docs and comments — they are the domain vocabulary, not decoration. **The governing rule, per
  ADR-0049:** units and measures (`TokenUsage`, `max_tokens`, `max_context_tokens`,
  `TokenBudget`) and technical port traits (`TokenCounterPort`, `LlmPort`, `EmbeddingPort`) keep
  plain industry names; domain roles, places and events get Medieval-Military names. `Treasurer`,
  the reserved output-side, cross-run spend-governance officer name, is named here as reserved
  only — it has no shipped type yet (Milestone 14) and does not join the enumerated term list
  above.
- **Error handling**: No `unwrap()`/`expect()`/`panic!` in library code; return `Result`. Layer-
  specific error enums converted at boundaries via `From`. `codebase/CONCERNS.md` lists existing
  violations to work down, not to imitate. Note the deliberate exception now shipping:
  `require_api_key()` in the live-API test harness panics by design — contested, see VERIFY-06.
- **Optional features degrade gracefully, never fatally**: RAG retrieval failure returns empty
  context and continues; memory extraction failure must not affect the Paladin response; a
  disabled autonomous layer must never fail core execution; Herald formatting errors fall back.
- **Methodology**: TDD (Red-Green-Refactor), rustdoc with compiling examples on all public
  items, `make clean-code` before committing, conventional commits.
- **Testing must work offline**: unit tests run with no external dependencies; anything needing
  Redis/MinIO/Qdrant/live APIs is feature-gated or `#[ignore]`d. The shipped three-tier strategy is
  Tier 1 always-in-CI, Tier 2 Docker-gated, Tier 3 API-key-gated. Provider API keys come from
  environment variables only — never CLI args, never config files, never logs.
- **Deploy targets**: Docker (distroless/slim, multi-arch amd64 + arm64) and Kubernetes.
  Image budget < 500 MB, pod startup < 30 s — both currently met.
- **Licensing/repo**: `github.com/DF3NDR/paladin-dev-env`. **The licence has three recorded
  answers** — the shipped root `Cargo.toml` says `license = "MIT"`, the M7 Epic 4 PRD and overview
  say MIT, and a signed decision checklist (approver `DF3NDR`, 2026-05-28, 551-package inventory)
  says **`MIT OR Apache-2.0`** with MPL-2.0 explicitly accepted for unmodified use. `deny.toml`'s
  permissive-only allow-list plus eight per-crate MPL-2.0 exceptions already follows the checklist.
  SEC-02 settles it; do not infer.
- **Dependency advisories are a gated, governed surface — and the governance gap is owner/expiry
  coverage, not synchronisation.** Both `cargo audit` and `cargo deny check` gate CI.
  **Corrected by ingest run 5:** `.cargo/audit.toml` and `deny.toml` **are in sync** on all five
  vulnerability advisories (`RUSTSEC-2023-0071`, `-2025-0111`, `-2026-0187`, `-2026-0194`,
  `-2026-0195`); run 4's "out of sync" finding is withdrawn. `deny.toml`'s ten extra entries are
  *unmaintained* notices — a different advisory class, labelled as such and authorised by Milestone
  10 Epic 4 FR-1 step 5. What remains: **13 of the 15 suppressions carry documented reasoning but
  no named owner and no expiry** (only the original two have a formal risk acceptance, owner
  Platform Security, **expiry 2026-09-30**); **Milestone 10 Epic 2 FR-3's schema requires neither**,
  so the configs comply and the policy is the gap; **the three 2026 vulnerability ignores are
  authorised by no ingested document**; and **`ci.yml` still runs two differently-configured
  `cargo audit` jobs** with the same display name, one bare and one with two inline `--ignore`
  flags. SEC-01 owns the set and the expiry; SUPPLY-01 deletes the duplicate job; SUPPLY-02 carries
  the owner/expiry schema and the three unratified ignores.
- **The `paladin-web` dependency-flow invariant is the strongest architectural rule in the
  workspace.** `paladin-web` depends on `paladin-ports` and `paladin-core` and **must not** depend
  on the `paladin-ai` facade; the registry and handlers depend only on the `PaladinExecutorPort`
  trait and the `Paladin` entity, and the concrete `PaladinExecutionService` and `AuthPort`
  implementation are injected at composition time by the server binary. Verified mechanically:
  `cargo tree -p paladin-web` must show no facade dependency. Stated three times across two
  Milestone 12 Epics — the clearest SPEC candidate in the corpus.
- **The HTTP agent surface is deliberately narrower than the embedded-library surface.** Agents
  served over HTTP are **LLM plus prompt only** — no Garrison memory, no Arsenal tools — stated
  once in a Milestone 12 Epic 2 non-goal and restated once by Epic 3. Whether that is planned scope
  or a permanent property of the topology is undecided (ORCH-04b), and the deployment-topologies
  decision matrix must say which.
- **Milestone 12's operational non-goals are load-bearing**: config is read once at startup (no
  hot-reload); the server binds **plain HTTP** and TLS is terminated by a proxy or ingress;
  authorization stops at `allowed_roles` plus an admin gate, with no finer-grained scopes; and
  configuration is **not** encrypted at rest — "secrets management is the operator's
  responsibility, as with LLM keys". API-key values should come from env or secret indirection, not
  committed config.
- **Crate dependency direction between leaf crates is contested, not settled.** M7 Epic 1 §6.1
  states "No extracted crate may depend on another extracted crate or on the `paladin` facade"
  absolutely; `crates/paladin-content` declares an optional `paladin-llm` edge behind its `llm`
  feature. Until HARD-05 restates the rule, treat leaf-to-leaf edges as requiring a decision rather
  than as permitted or forbidden.
- **`actix-web` is banned**, not merely unused: `deny.toml:99-103` denies it with the reason
  "paladin-web standardizes on axum; no second web framework". Reintroducing a second HTTP framework
  is a deliberate, reviewed decision — the guardrail is live and enforced in CI.
- **Edition is mixed, and the documents disagree too**: verified 2026-07-30, the root package
  and every crate declare `edition = "2024"` **except** `crates/paladin-ports` and
  `crates/paladin-notifications`, which declare `"2021"`. Milestone 5 Epics 1-4 require 2021 and
  Epic 5 plus the milestone overview require 2024, so neither the code nor the record is
  self-consistent. Builds succeed today but the mix is brittle (`codebase/CONCERNS.md`). ARCH-03(a)
  records the answer; REL-02 applies it.

## Key Decisions

<!-- LOCKED DECISIONS. See .planning/decisions/ for the full ADR text behind each row — this
     table links to it rather than restating it. -->

| Decision | Rationale | Outcome |
|----------|-----------|---------|
| [BattalionConfig field set](.planning/decisions/0001-battalion-config.md) (ADR-0001) | `battalion/mod.rs:37` (`REQ-battalion-config-v1`, Epic 4 FR-4.1) is the authoritative field set, confirmed by direct grep; the `citadel.rs:280` struct is a self-described placeholder, not a competitor, and is renamed `BattalionCheckpointConfig` with its serde shape unchanged rather than merged or deleted. | ✓ Good — applied in Phase 2 (`citadel.rs:284` now `BattalionCheckpointConfig`, serde shape unchanged); superseded by ADR-0059 (2026-10-09) |
| [BattalionResult field set](.planning/decisions/0002-battalion-result.md) (ADR-0002) | The shipped struct at `battalion/mod.rs:549` is a merged superset satisfying all three competing positions (Epic 4 FR-4.2, Epic 5 FR-5, Epic 8 FR-7) at once, per `intel/code-verification.md`'s explicit "do not plan a reconciliation task" — a recording task, not a reconciliation. | conforms; superseded by ADR-0059 (2026-10-09) -- node_errors element type |
| [Formation minimum Paladin count](.planning/decisions/0003-formation-min-paladins.md) (ADR-0003) | Formation relaxes its minimum to one Paladin (an integer bound, 0 still rejected), resolving the live contradiction between `Formation::validate`'s ≥2 rejection and the Commander's passing `test_auto_selects_formation_for_single_paladin`; Majority aggregation's independent 3-Paladin minimum is untouched. | ✓ Good — applied in Phase 2 (`formation.rs:108-112` rejects only the empty case) |
| [Temperature validation](.planning/decisions/0004-temperature-validation.md) (ADR-0004) | Validation becomes provider-aware via a new `temperature_range: Option<(f32, f32)>` on `ProviderCapabilities`, falling back to the existing global `[0.0, 1.0]` when a provider declares none — making DeepSeek's documented `0.0–2.0` range reachable through the normal Paladin path for the first time. | ✓ Good — applied in Phase 2 (`llm_port.rs:777`; all three adapters populate it, DeepSeek 0.0-2.0 now reachable) |
| [Herald trait signature](.planning/decisions/0005-herald-trait.md) (ADR-0005) | The shipped trait at `herald.rs:49` ships the v2 fallible form (`Result<String, HeraldError>` throughout except the deliberately infallible `format_error`), matching Epic 8 §6.2 and making FR-10's graceful-degradation requirement expressible. | conforms |
| [Project-wide test coverage gate](.planning/decisions/0006-coverage-gate.md) (ADR-0006) | Measured **84.79%** workspace line coverage against commit `9be788c8e9c744ec3a6aad20b64110fb85925de4`, truncated to an **84%** hard-fail floor effective from the first run — freshly measured, not carried forward from a stale baseline. | — Pending — floor honoured by measurement (85.56% / 85.92% in Phase 3) but not yet wired into CI; PIPE-02, Phase 15 |
| [Workspace version is 0.7.0](.planning/decisions/0008-workspace-version-0-7-0.md) (ADR-0008) | The Milestone 6 facade change was breaking but already shipped inside the pre-1.0 series, so SemVer's pre-1.0 convention expresses it as a minor bump; `0.7.0` is the branch's own declared intent and the next lockstep figure in the ORCH-05 chain, confirmed by the human user 2026-08-03. | ✓ Good — executed in Phase 4; all twelve manifests and internal pins converged on 0.7.0 |
| [Workspace Rust edition is 2024](.planning/decisions/0009-workspace-rust-edition-2024.md) (ADR-0009) | Ten of twelve manifests already declared `edition = "2024"`; the toolchain (pinned `1.97.1`) has supported it since Rust 1.85, so the two stragglers (`paladin-ports`, `paladin-notifications`) were bumped forward rather than the other ten moved back. Closes `CONCERNS.md`'s false "does not exist in stable" claim. | ✓ Good — executed in Phase 4; `paladin-ports` and `paladin-notifications` bumped, 12/12 on edition 2024 |
| [Grove routing model from configuration](.planning/decisions/0013-grove-routing-model.md) (ADR-0013) | `GroveConfig.routing_model: Option<String>` replaces the hardcoded `"gpt-4"` literal; when absent under `RoutingStrategy::LlmRouting`, routing hard-errors with `BattalionError::RoutingError` and no fallback of any kind, a deliberate one-way runtime break the human user approved as `proceed-as-locked`, observable from `GroveExecutionService::execute()` — not only from internal routing helpers. | ✓ Good — field, builder setter and guard shipped by Phase 6 plan 06-01; `06-VERIFICATION.md` found the no-fallback guard unreachable from the public entry point (`route_task`'s blanket fallback arm intercepted it); closed by plan 06-08's pre-dispatch resolution in `route_task`, with `test_grove_llm_routing_errors_when_routing_model_absent_through_execute` as the named `execute()`-level exerciser |
| [Milestone 4-6 tier numbering](.planning/decisions/0014-milestone-4-6-tier-numbering.md) (ADR-0014) | The directory/task-list numbering is authoritative (Milestone 4 = Tier 1, 5 = Tier 2, 6 = Tier 3); every internal "Milestone 1/2/3" reference in these three milestones' own documents is a tier label, not a competing milestone number, closing the second of the corpus's two numbering collisions alongside ADR-0010. | conforms |
| [`paladin-core` / `paladin-ports` dependency allowlist](.planning/decisions/0015-core-ports-dependency-allowlist.md) (ADR-0015) | Rebaselines the "six-crate, exhaustive" allowlist against the measured fourteen/eleven dependencies and states the enforceable invariant (no provider SDK, transport client, storage driver or web framework) independently of the count; `tokio` in `paladin-core` gets its own written justification. | conforms |
| [Port value-type ownership](.planning/decisions/0016-port-value-type-ownership.md) (ADR-0016) | `paladin-core` owns `PaladinResult`, `StopReason` and `TokenUsage`; `paladin-ports` re-exports them. Promotes the Epic 1 Approved-but-DOC decision record into the ADR corpus so it outranks the later PRD that would have reintroduced the upward dependency it removed. | must change — Phase 8 / DEBT-05 collapses the two duplicate `TokenUsage` copies into re-exports of the canonical definition |
| [LLM configuration bridge location](.planning/decisions/0017-llm-config-bridge-location.md) (ADR-0017) | The shipped `crates/paladin-llm/src/config/bridge.rs` location is accepted; Epic 4's circular-dependency concern was real when written but the cycle no longer exists because Milestone 6 moved the config types down into `paladin-llm`, not the bridge up. | conforms |
| [Milestone 6 facade re-export policy](.planning/decisions/0018-m6-facade-reexport-policy.md) (ADR-0018) | The no-shim posture stands as policy; Milestone 6 removed publicly reachable import paths, a breaking change absorbed as a minor bump under pre-1.0 semantics per ADR-0008. Clause (iv) amended 2026-08-06 (plan 07-13): the pre-existing battalion shim mechanism outlived the retired `use_cases/` directory under a Milestone 8 rename. | conforms |
| [Binary-target architecture](.planning/decisions/0019-binary-target-architecture.md) (ADR-0019) | Ratifies the three shipped binary targets (`paladin`, `paladin-cli`, `paladin-server`), each with a stated purpose, and records that `structopt`'s only consumer is the un-gated `paladin` binary and that `paladin-herald` re-introduces two of the three CLI-only dependencies unconditionally. | must change — Phase 16 writes the mdbook page; Phase 8's CLI-isolation requirement inherits the `structopt`/`paladin-herald` re-scoping |
| [Build-time benchmark target restated per scenario](.planning/decisions/0020-build-benchmark-per-scenario.md) (ADR-0020) | Transcribes the report's five per-scenario figures (two pass, three fail against ≥ 50%) and declines the report's own recommended re-measurement against a mid-tree baseline, with the reason recorded so no phase inherits an unfundable task. | conforms |
| [CLI placement in the application layer](.planning/decisions/0021-cli-application-layer-placement.md) (ADR-0021) | Ratifies `src/application/cli` as the CLI input adapter's home, closing `PROMOTION.md`'s second Phase-7-owned candidate; corrects an earlier research claim that the module declaration was un-gated — it is `#[cfg(feature = "cli")]`-gated at both the module and its re-export. | conforms |
| [Milestone 4 Epic 2 FR-8 deprecation requirement withdrawn](.planning/decisions/0022-deprecation-requirement-withdrawal.md) (ADR-0022) | `grep -rn '#\[deprecated' src crates` returns 0; the epic's own `DEPRECATIONS.md:81` IMMEDIATE DEPRECATION section names no candidate ("None identified yet..."). Zero `#[deprecated]` attributes is the correct terminal state for the 0.7.0 tree, not an unfinished task — manufacturing a deprecation to satisfy a grep would be dishonest closure. | must change — Phase 8 itself is the executor; plan 08-06 performs the three-way reconciliation (ADR-0022, `DEPRECATIONS.md`, `stable-api.md`) |
| [CLI dependency isolation and the binary/Herald surface](.planning/decisions/0023-cli-dependency-isolation.md) (ADR-0023) | ROADMAP criterion 4 is stricter than the `superseded by shipped code` verdict Phase 7 recorded — `structopt`, `colored` and `comfy-table` still compiled unconditionally into a library-only build. Migrates `src/main.rs` to `clap` v4 and gates the `paladin` binary behind `required-features = ["cli"]`; gives `paladin-herald` its first `[features]` section. | must change — Phase 8 itself is the executor; plans 08-07/08-08 perform both sites' code and the downstream build-surface sweep |
| [RustSec exception governance](.planning/decisions/0024-rustsec-exception-governance.md) (ADR-0024) | Four surfaces encoded this workspace's RustSec suppression posture at four different times by four different mechanisms; `SECURITY-EXCEPTIONS.md` becomes the one authoritative governance register (ten live rows, all eleven fields non-empty), extending M10 Epic 2 FR-3's four-field schema with owner and review date, ratifying the three unauthorised 2026 vulnerability ignores on concrete compensating controls, reassigning owner to `DF3NDR`, and renewing the 2026-09-30 acceptance to per-advisory `2026-12-31` dates. | must change — Phase 9 itself is the executor; plan 09-06 reconciles `deny.toml`/`.cargo/audit.toml` to the register and lands `scripts/check-advisory-register.sh` — SEC-01 |
| [Licence posture](.planning/decisions/0025-licence-posture.md) (ADR-0025) | Three positions were live (a signed `MIT OR Apache-2.0` checklist, an `MIT`-only PRD, and a shipped `license = "MIT"` manifest); the repository owner selected the dual expression via a blocking checkpoint. All eleven manifests now declare `MIT OR Apache-2.0`, with `LICENSE-MIT`/`LICENSE-APACHE` added and the PRD's single-licence claim annotated superseded. | must change — Phase 9 itself is the executor; plan 09-05 applies the expression across every manifest and licence file — SEC-02 |
| [crates.io name-collision guard](.planning/decisions/0026-crate-name-collision-guard.md) (ADR-0026) | Package-name collisions cost Epic 4 two renames and a NO-GO cycle, with no guard earlier than a release-time dry run. An offline, bidirectional allow-list guard (`.crate-names.txt` + `scripts/check-crate-names.sh`) now runs on every pull request; the accepted residual cost is stated explicitly — a genuinely novel name is still a human check against crates.io, not a CI one. | must change — Phase 9 itself is the executor; plan 09-04 lands the guard in the required `cargo-deny` CI job — SEC-03 |
| [`Dockerfile.chef` planner-stage supersession](.planning/decisions/0027-dockerfile-chef-planner-stage.md) (ADR-0027) | M7 Epic 2 FR-01's nine-manifest planner-stage enumeration was itself the staleness defect SEC-05 names, not just the one crate it omitted. Deleted rather than extended — planner-stage crate coverage is now structural (`COPY crates ./crates`), citing cargo-chef's own upstream documentation for why the enumeration never delivered the cache-tightness claimed; the caching claim itself is recorded as not measured (Docker is absent from this environment). | must change — Phase 9 itself is the executor; plan 09-03 performs the deletion — SEC-05 |
| [Milestone 8's authoritative account — the 2026-06-04 reconciliation](.planning/decisions/0028-m8-reconciliation-authoritative.md) (ADR-0028) | Two Milestone 8 documents (`facade-audit.md`, `infrastructure-adapter-disposition.md`) classified ~4,400 LOC of orphaned, uncompiled duplicate files as "active bridges that stay"; the 2026-06-04 reconciliation is authoritative instead, with its orphan test preserved as a runnable procedure and three in-execution corrections (`paladin_registry.rs` consolidated not deleted, `sqlite_*_repository.rs` made non-optional not deleted, the rest genuinely orphaned) carried into the record. | conforms — Phase 10 plan 10-02 — HARD-02 |
| [Version trajectory — `v0.1.0-rc.1` as closed history](.planning/decisions/0029-version-trajectory-history.md) (ADR-0029) | `v0.1.0-rc.1` (commit `a9530fc`, 2026-05-28, all ten crates, GO sign-off) is recorded as closed history, not current state — the tree is four minors past it at `0.7.0`; REL-01 already converged on `0.7.0` (ADR-0008) and is not re-opened. A `## Trajectory` table is left for Phase 13 / ORCH-05 to append `v0.3.0`-`v0.6.0` to. | conforms — Phase 10 plan 10-03 — HARD-03 |
| [Milestone 7's self-numbering collision — directory numbering is authoritative](.planning/decisions/0030-milestone-7-self-numbering.md) (ADR-0030) | The Milestone 7 overview titles itself "Milestone 4" and credits "Milestones 1-3" with work the directory numbering assigns to Milestones 4-6 — the fourth instance of this corpus's numbering collision, citing ADR-0010 and ADR-0014 as precedent and discharging the Roadmap Extension Protocol's predicted fifth instance. | conforms — Phase 10 plan 10-03 — HARD-04 |
| [The extracted-crate dependency rule as a default-build invariant](.planning/decisions/0031-extracted-crate-dependency-rule.md) (ADR-0031) | M7 Epic 1 PRD §6.1's absolute "no extracted crate may depend on another extracted crate or the facade" is restated as a default-build invariant — checkable via `cargo tree --no-default-features` — legalising `paladin-content`'s existing non-default, facade-gated `llm` feature rather than removing a shipped capability. | conforms — Phase 10 plan 10-04 — HARD-05 |
| [PDF extraction is unconditional; the inert `pdf` feature and the -0187 reachability path](.planning/decisions/0032-pdf-extraction-capability.md) (ADR-0032) | `pdf = []` gates no dependency and no code while `pdf-extract` is an unconditional dependency of `paladin-content` — PDF extraction ships in every build regardless of the feature. The inert feature is deleted (not wired), the consumer-visible cost recorded in `CHANGELOG.md`, and `.cargo/audit.toml`'s `RUSTSEC-2026-0187` reasoning corrected to the true reachability path. | must change — Phase 10 itself is the executor; plan 10-05 performs the deletion and the two config corrections — HARD-06 |
| [One `cargo doc` bar — ratified, measured, and its residue](.planning/decisions/0033-cargo-doc-warning-bar.md) (ADR-0033) | `cargo doc --workspace --no-deps` already ships a zero-warning gate in the required `lint` CI job — ratified as the project's one bar over M8 Epic 5 FR-19's weaker "warnings acceptable". The tree's measured red state (exit 1, 20 warnings across `paladin-web`/`paladin-battalion`/`paladin-ai`/`paladin-herald`) is recorded with Phase 16 / DOCS-03 as owner; DEBT-03 recorded discharged by Phase 8. | must change — Phase 10 itself is the executor; plan 10-06 brings `release-check`'s doc-test step to CI's strength; the warning residue itself is Phase 16 / DOCS-03's — HARD-07 |
| [D1–D4 facade relocation disposition](.planning/decisions/0034-d1-d4-facade-relocation-disposition.md) (ADR-0034) | Each of D1 through D4 carries a verb, a named owner, and — where deferred — a concrete trigger, instead of an effort/risk rating: D1 defers to a facade-wide no-alias sweep, D2's `user_service.rs` split is withdrawn to a three-owner split, `content_service.rs`/`event_manager.rs` and D3/D4 each defer to their own named trigger, and no relocation executes this phase. | conforms |
| [`paladin-ml` leaf-crate placement condition](.planning/decisions/0035-paladin-ml-leaf-crate-placement.md) (ADR-0035) | Any future TensorFlow adapter goes into a dedicated `paladin-ml` leaf crate with the `ml` flag on that crate, never back into the facade, and `paladin_ports::input::ml_port::MlPort` stays in the workspace — promoting the condition out of a DOC's precedence into an ADR without creating the crate or reintroducing the adapter. | conforms |
| [The audit-suppression single-source topology invariant](.planning/decisions/0036-audit-suppression-single-source-topology.md) (ADR-0036) | An advisory suppression may be expressed only in `.cargo/audit.toml` or `deny.toml`, never as an inline `--ignore` flag in a `.github/workflows/*.yml` file; ADR-0024 owns suppression *contents* (which advisories, whose sign-off), this ADR owns suppression *topology* (which files may legally carry one at all), and `scripts/check-workflow-suppressions.sh` — wired into `make check-gates` and `ci.yml`'s `cargo-deny` job — is what turns the invariant into a gate rather than a comment. | conforms |
| [The agent route surface is `/v1`](.planning/decisions/0037-agent-route-surface-v1.md) (ADR-0037) | Four Milestone 12 Epics' unprefixed route text (`POST /agents/{id}/execute`, etc.) is superseded provenance, not a live contract; the committed `crates/paladin-web/openapi.json` drift-guard baseline settles the question by construction — all six agent paths are `/v1`-prefixed, live-tested by `spec_paths_are_versioned_under_v1` and drift-guarded by `openapi_matches_committed_baseline`. The one live consequence, `docs/src/deployment-topologies/sidecar.md:29`'s unprefixed route reference, is corrected to match. | must change — Phase 13 itself is the executor; plan 13-08 performs the `sidecar.md` correction — ORCH-03(a) |
| [`AgentProvisioner` placement — stays in `paladin-web`](.planning/decisions/0038-agent-provisioner-placement.md) (ADR-0038) | `AgentSpec`, the type the trait's only method takes, derives `utoipa::ToSchema` and is documented as sent in the body of `POST /agents` — an OpenAPI-annotated HTTP request DTO, not a portable core type; `paladin-ports` carries no `utoipa` dependency, and promoting the trait there would be the first `paladin-ports` dependency whose entire reason to exist is web-framework documentation tooling, exactly the class ADR-0015 Decision (i) bars. Ratified at plan 13-09's blocking checkpoint by a human operator (D-00i). | conforms — Phase 13 plan 13-09 — ORCH-04(a) |
| [Garrison and Arsenal absent from HTTP-served agents — a permanent topology property](.planning/decisions/0039-http-topology-no-garrison-no-arsenal.md) (ADR-0039) | The absence of Garrison (memory) and Arsenal (tools/MCP) wiring on HTTP-served agents, previously stated once in a Milestone 12 non-goal, is ratified as a **permanent property of the shipped topology** rather than planned scope — `AgentSpec` has no fields for memory or tool configuration, and expressing an MCP server's identity, credentials and lifetime in a JSON request body is genuine API design no milestone has scheduled. `docs/src/deployment-topologies/http-service-host.md` and `overview.md` now state the limitation in prose. Ratified at plan 13-09's blocking checkpoint by a human operator (D-00i). | must change — Phase 13 itself is the executor; plan 13-09 performs both doc-page corrections — ORCH-04(b) |
| [LLM-native tool calling deferred](.planning/decisions/0042-llm-native-tool-calling-deferred.md) (ADR-0042) | Deferred as a future capability with a named trigger and owner rather than left implicit; the shipped text-protocol tool loop is the supported path until the trigger fires. | — Pending — trigger not met through v0.10.0; `ResponseFormat` (Phase 26) reaches the wire but tool calling stays on the text protocol |
| [GitHub Flow trunk model and the trigger surface](.planning/decisions/0043-github-flow-trunk-and-trigger-surface.md) (ADR-0043) | One trunk (`main`), short-lived feature branches, PR merge as the only path to `main`, workflow triggers bounded to that surface. | ✓ Good — every v0.9.0/v0.10.0 release merged by PR (#50, #55, #56); tags cut on `main` merge commits per the Phase 29 two-SHA rule |
| [Branch protection posture](.planning/decisions/0044-branch-protection-posture.md) (ADR-0044) | Required checks, review count and bypass removal recorded as a ruleset, not a convention. | ✓ Good — live 44-context ruleset read per-job at PR #56 (118 success / 6 skipped / 0 failure); the temporary `release/*` bypass of 2026-09-21 is to be removed |
| [Additional LLM provider selection study](.planning/decisions/0045-additional-llm-provider-selection.md) (ADR-0045) | Providers chosen by a recorded study before adapters were written (PROV-01). | ✓ Good — the survivors shipped in Phase 17 and passed the Phase 26 conformance close-out (RT-06) |
| [Facade LLM feature-flag wiring, default build preserved](.planning/decisions/0046-facade-llm-feature-flag-wiring.md) (ADR-0046) | New provider adapters wire into the `paladin-ai` facade behind `llm-*` flags without changing `default = ["llm-openai"]`. | ✓ Good — `cli_isolation` guard now asserts the manifest's declared default list (Phase 36.1) |
| [`design-and-architecture.md` disposition](.planning/decisions/0047-architecture-appendix-disposition.md) (ADR-0047) | Archived rather than rewritten; Sentinel re-anchored; diagram clause recorded. | ✓ Good — Phase 35 archived five appendix pages under ADR-0047 banners and added the ADR index page |
| [`paladin-eval` as a published composition crate](.planning/decisions/0048-paladin-eval-composition-crate.md) (ADR-0048) | The eval harness composes engine, ports and adapters, so it cannot live in `paladin-core` or `paladin-ports` without inverting the dependency rule; it ships as its own leaf crate, published with the workspace. | ✓ Good — `paladin-eval` landed in Phase 28 (scenario format, `ScenarioLlm`, twelve evaluators), first published to crates.io by the pipeline at `0.10.1` with non-null `trustpub_data` (Phase 37.1) |
| [`Commissary` design, rename rationale, and rejected names](.planning/decisions/0049-commissary-design-and-rename.md) (ADR-0049) | The shipped `crates/paladin-llm/src/services/commissary.rs` re-ports the abandoned branch's `Quartermaster` design (`git show origin/feature/quartermaster-prompt-budgeting:.planning/decisions/0010-prompt-context-budgeting.md`) under verified-free Medieval-Military vocabulary confirmed by port commits `348f5910`/`35fd8390`, keeping the `verify_fits` guard + `dispense` allocator, fail-loud/never-silent stance unchanged. | ✓ Good — applied Phases 30-33: `Commissary` kept and anchored (ADR + mdBook page), `Commissary::dispense` is the sole production rationing caller (Phase 33); no rename |
| [`Treasurer` reserved for cross-run spend governance](.planning/decisions/0050-treasurer-reservation.md) (ADR-0050) | Reserves the output-side spend-governance officer name (allowances, per-model pricing, `ExecutionMetadata.cost_estimate` production, pacing) that *installs* rather than replaces the per-run `TokenBudget` at `src/application/services/paladin/middleware/limits.rs`, owned by Milestone 14; `grep -rn Treasurer crates src` returns 0/0 at authoring time (2026-09-14). | ✓ Good — reservation honoured through v0.10.0: `cost_estimate` rustdoc reservation and the downstream guardrail landed (Phase 30); no `Treasurer` code in-tree; Milestone 14 candidate; Milestone 14 build began Phase 38 (ADR-0052/0053) |
| [Token-economy Phases 31-33 land as clean breaks inside the untagged v0.10.0](.planning/decisions/0051-token-economy-versioning-x03-supersession.md) (ADR-0051) | Supersedes v0.10.0 corpus rule X-03 (`.project/v0.10.0/00-program-overview.md` line 44) for Phases 31, 32 and 33 only, on the operator's 2026-09-14 decision, with every break still recorded as a `MIGRATION.md` §9.2 row and a `cargo semver-checks` allowlist row as documentation for the downstream refactor, never as a compatibility shim. | ✓ Good — applied Phases 31-33: every clean break carries a `MIGRATION.md` §9.2 row and a `cargo semver-checks` allowlist row, no shims; scope held to Phases 31-33 only |
| [Mid-run Treasurer enforcement attachment point](.planning/decisions/0052-mid-run-treasurer-enforcement.md) (ADR-0052) | Metering lives in a pricing decorator (`PricingLlmAdapter`) at the `LlmPort` boundary on both `WarEngine` and `PaladinExecutionService` run paths; the mid-run halt is raised at the engine's superstep boundary (a `WaypointStatus::Halted` Waypoint) and the agent loop's existing `TokenBudget` `after_model` cutoff, with `AgentRuntimeConfig::build_chain` confirmed to have zero production callers today and staying unwired for the engine path. | ✅ Implemented — metering Phase 38 (`PricingLlmAdapter`); halts Phase 42 (2026-10-07): `SpendGuard` at the superstep boundary, `TokenBudget` `after_model` cutoff on the agent loop, ADR-0057 |
| [Treasury ledger balance model](.planning/decisions/0053-ledger-balance-model.md) (ADR-0053) | Append-only ledger, balance derived on read (D-14); `reserve`/`settle`/`release` row kinds with signed contributions, `i64` nano-unit amounts with an ISO 4217 currency code (D-02/D-15); settlement idempotency key `(run_id, superstep, attempt)` kept exactly as D-15 locked it, with one settlement per superstep attempt aggregating every Paladin node's cost — the operator's checkpoint decision, 2026-09-25 (superstep-aggregate over the per-node-extended-key alternative); PostgreSQL/SQLite/in-memory SUM-then-reserve serialization named; DDL left to Phase 39. | ✅ Implemented — Phase 39 (2026-09-28): `007_create_treasury_ledger_table.sql` in both dialects, three adapters, one contract suite |
| [Tenant identity is server-derived; run reads are tenant-scoped with an operator (Admin) bypass](.planning/decisions/0054-tenant-scoped-run-reads.md) (ADR-0054) | The tenant is looked up from operator config inside `authenticate()` and nowhere else (D-02); every API key and bearer deployment must map to a tenant, with no implicit default (D-05); the visibility unit is the tenant with an Admin bypass and an unattributed run is Admin-only (D-11/D-10); one shared `RunReadScope` rule is applied by `RunQuery.scope` inside every adapter and by `load_visible_run` on every `/runs/{run_id}*` route (D-12/D-13); a hidden run is the missing-run `404`, never `403`. Thread routes stay unscoped (open `WINDOWS.md` row); schedule-fired runs stay unattributed (Phase 41). | ✅ Implemented — Phase 40 (2026-09-29): `principal.rs`, migration `008`, `load_visible_run`, route-matrix test, `tenant_scoped_run_read_tracer` |
| [Dev/test and reference object store is RustFS](.planning/decisions/0055-dev-test-reference-object-store-rustfs.md) (ADR-0055) | Every live configuration (CI service containers, test and dev compose, devcontainer, contract-suite local mode, Kubernetes manifest) runs `rustfs/rustfs:1.0.0` with its manifest-list digest, replacing the community MinIO images Docker Hub deleted and quay.io then locked (D-03); the existing `rust-s3` adapter is reused and proven by the 11-case `FileStoragePort` contract suite (D-08), its own path-style bucket create replaces the `mc` bootstrap (D-05), and `MinioAdapter`/`MinioConfig`/`APP_MINIO_*` keep their names (D-10); `k8s/rustfs.yaml` is the one manifest for the smoke test and the reference deployment (single-node, `emptyDir`, console off, non-root), production pointing the same adapter at AWS S3, a managed endpoint or MinIO (D-11). | ✅ Implemented — Phase 45 (2026-09-30): `k8s/rustfs.yaml`, the `rustfs` compose services, the CI contract-suite steps, `file_storage_integration_tests` |
| [Allowance admission model: tumbling UTC windows, check-only admission, every-limit composition, store-deduped notices](.planning/decisions/0056-allowance-admission-model.md) (ADR-0056) | Windows are tumbling and aligned to the UTC epoch, computed from the store clock only, with an accepted up-to-2x burst across one boundary (D-01); every configured limit must fit, evaluated key-window → key-lifetime → tenant-window → tenant-lifetime, and an absent entry is unlimited and never read (D-03); admission is a check only with no hold, and the same-instant over-admission race is accepted and accepted rather than closed — ADR-0057 (Phase 42) keeps the boundary check-only, bounding the race to one superstep per run (D-05, ADR-0052; ADR-0056's dated note records the supersession); no role bypass, the Treasurer receives an identity and no role (D-09); fail closed when an allowance applies (D-10); once-per-window notices are enforced by a unique index with `''`/epoch sentinels, claim-before-insert with abandon (D-16). The 41-01 checkpoint resolved option-b: the design as proposed plus the operator webhook payload amended to twelve keys (`tenant_id`, `api_key_id` names). | ✅ Implemented — Phase 41 (2026-10-04): `treasurer/`, `allowance.rs`, `TreasuryLedgerPort::balance`, migrations `010`/`011`/`012`, `429 allowance_exhausted`, `allowance_admission_tracer`, `allowance_warn_path_tracer` |
| [Mid-run halt contract: check-only boundary, typed halt cause, fork-as-resume, derived agent budget](.planning/decisions/0057-mid-run-halt-contract.md) (ADR-0057) | The engine consults a `SpendGuard` port once per superstep boundary after the cancel signals (cancel wins at the same boundary) and halts fail-closed with `ledger_unavailable`; the halt reason is one `reason`-tagged wire object built once (`HaltReason::wire_json`) and persisted on the run row before the status flips; resume is a fork from the Halted Waypoint; the agent loop's budget is derived in `i128` from the tightest remaining allowance at the model's dearest price axis, tightest-wins against the operator figure, unpriced models refused 422; a drain emits no `done`; operator notices are once per window through the Phase 41 store. The 42-01 gate resolved option-b: the design as proposed plus an informational `halt_reason` on a true stream whose terminal usage crossed the figure. | ✅ Implemented — Phase 42 (2026-10-07): `spend_guard.rs`, `treasurer/{evaluate,guard,derive}.rs`, migrations `013`/`014`, `engine_spend_halt_tracer`, `agent_execute_halts_on_the_derived_budget`, `every_halt_cause_maps_to_one_status_on_every_leg` |
| [Rate pacing (the Cadence): a gate-not-retry decorator, fleet pacing through Redis, a fail-open stampede lock](.planning/decisions/0058-rate-pacing-cadence.md) (ADR-0058) | Pacing is a stateless `LlmPort` decorator (`CadenceLlmAdapter`) composed as `Pricing(Cadence(provider))` that gates and never retries (D-00a/D-00c): every provider adapter surfaces its first 429 (D-02, extended to DeepSeek and Gemini) carrying the typed `RateLimitExceeded { retry_after, hints }` filled by one shared header parser, and the gate honours the provider delay as a minimum, refusing a wait beyond `max_wait_secs` (D-06); fallback chains pace first and hop last within `fallback_pace_budget_secs` (D-03); fleet pacing is `RedisCadence` with one atomic Lua script per operation on the Redis server clock (PACE-03) wrapped in `ResilientCadence`, which latches on the first backend error, falls back to the in-process gate at `degraded_multiplier`, warns once per outage under the `paladin::cadence` log target and recovers on its own (D-05, Open Question 5); the stampede lock is set-if-absent with expiry, `FencingToken::{Distributed, Local}` and delete-only-if-owner, fail-open (D-13), consumed by `WarEngine::with_cadence` around the cache miss-to-put window with a fenced write through one defaulted `NodeCachePort::put_fenced` — the one deliberate reading of D-00d/D-11, flagged for the operator (D-14). | ✅ Implemented — Phase 43 (2026-10-09): `cadence_port.rs`, `paladin-storage/src/cadence/{in_memory,redis,resilient,contract_tests}.rs`, `paladin-llm/src/{cadence,rate_limit_headers}.rs`, `src/infrastructure/cadence.rs`, `cadence_tracer_paces_a_real_openai_429_end_to_end`, `cadence_fleet_429_on_one_worker_slows_the_other`, `cadence_with_redis_down_still_paces`, `stampede_lock_tests` |
| [Legacy Battalion error, retry and timeout surfaces and the stringly PaladinError LLM variant leave the tree as a clean break in v0.11.0](.planning/decisions/0059-legacy-clean-break-removal.md) (ADR-0059) | Supersedes corpus rule X-03 for Phase 44 only (D-00a): every other public API is still governed by X-03, a later removal records its own supersession, and ADR-0051 is copied as a shape, never inherited. `BattalionConfig` trades `timeout_seconds` / `retry_policy` / `error_strategy` for one `aegis: Aegis` field whose timeout bounds each attempt through one crate-private runner (no whole-Battalion wall clock); `BattalionResult.node_errors` becomes the structured `node_error::NodeError` (one-way); `transience()` is the single classification source for the Conclave and the circuit breaker (Transient only). Every break carries a `MIGRATION.md` 9.2 row and, when marked `Y`, an allowlist entry per measured lint. Supersedes ADR-0001 and ADR-0002. | ✅ Implemented — Phase 44 (2026-10-11): `crates/paladin-battalion/src/aegis_attempt.rs`, `paladin-core/src/platform/container/battalion/{mod,conclave}.rs`, `paladin-battalion/src/{formation,phalanx,campaign}_service.rs`, `commander.rs`, `conclave_execution_service.rs`, `paladin-herald/src/{json,markdown,table}_herald.rs`, `src/infrastructure/resilience/circuit_breaker.rs`, `tests/legacy_removal_guard.rs`, `commander_campaign_honours_aegis_per_attempt_timeout_end_to_end`, `aegis_attempt::tests`, `formation_bounds_each_attempt_not_the_run`, `phalanx_bounds_each_attempt_not_the_run`, `commander_builder_default_bounds_each_attempt`, `commander_conclave_bridge_derives_retry_attempts`, `conclave_retry_predicate_is_transient_only`, `circuit_breaker_counts_transient_failures_only`, `battalion_result_rejects_v0_10_node_errors_shape`, `legacy_surfaces_are_gone_from_the_tree`; Code Conformance `conforms` |
| [The base-layer wrapper becomes Entity<T> and "node" is reserved for the graph, as a clean break in v0.11.0](.planning/decisions/0060-base-entity-rename.md) (ADR-0060) | Supersedes corpus rule X-03 for Phase 48 only (decision (a)): ADR-0051 and ADR-0059 are copied as a shape, never inherited, and no deprecated alias is kept because a renamed field cannot be aliased. `Node<T>` becomes `Entity<T>` with payload `data`; persisted JSON keeps loading through serde read-aliases that are data compatibility, not an API shim, and a v0.10 binary cannot read v0.11 output (decision (c)). The five unused base items are retained pending the content / general data orchestration review, with a bounded list of entity-sense identifiers left inside them (decision (g)); the citadel placeholder types are unified with the real `PaladinData` / `PaladinStatus` (decision (h)); and "node" means a vertex in a WarGraph or Campaign graph while "Entity" means the base-layer wrapper, pinned by `tests/entity_rename_guard.rs` (decision (i)). | ✅ Implemented — Phase 48 (2026-10-14): `crates/paladin-core/src/base/entity/wrapper.rs`, `paladin-core/src/base/service/entity_version_service.rs`, `paladin-core/src/platform/container/{citadel,content,prompt}.rs`, `paladin-core/src/base/mod.rs`, `tests/entity_rename_guard.rs`, `entity_surfaces_are_renamed_in_the_tree`, `scanner_reports_planted_entity_rename_violations`, `pre_rename_citadel_snapshot_loads_through_file_citadel`, `entity_serde_compat` (11 tests), `entity_version_rejects_both_key_spellings`, `v0_10_citadel_statuses_load_into_the_unified_status`; Code Conformance `conforms` |
| [Per-model parameter support: refuse an explicit value the target cannot honour, omit an auto-selected one visibly](.planning/decisions/0061-per-model-parameter-support-policy.md) (ADR-0061) | Amends ADR-0004 (supersedes its amendment A2 only). An explicit sampling parameter (temperature, `top_p`, penalties, stop sequences) that the target model cannot honour is refused at build time by name; an auto-selected value is omitted with a `warn!` and the `paladin.params_omitted` response-metadata key, never silently and never clamped. The shape is an additive `#[non_exhaustive]` `ModelProfile` returned by `LlmPort::model_profile` (default `None`), leaving `ProviderCapabilities` untouched; the Pricing, Cadence and Fallback decorators forward it (a fallback chain's profile is the intersection of its hops'). Owner readings R-1 (run-metadata reach: option-b, `PaladinResult.run_metadata` and the stream's terminal chunk) and R-2 (usage-cap evidence: all five compat presets accepted unverified) were answered 2026-10-16. | ✅ Implemented — Phase 50 (2026-10-16): `crates/paladin-ports/src/output/model_profile.rs`, `paladin-llm/src/{sampling,registry/mod,registry/seeded,response_guards,window,fallback}.rs`, `paladin-llm/src/config/{llm,layers,bridge}.rs`, `paladin-llm/src/provider_factory.rs`, `src/application/services/paladin/paladin_builder.rs`, `tests/provider_swap_matrix.rs`, `docs/src/user-guides/switching-providers.md` (drift test `switching_providers_page_lists_every_seeded_model`); Code Conformance `conforms` |
| [Reasoning effort: one provider-neutral setting, honoured exactly or refused before HTTP](.planning/decisions/0062-reasoning-effort-fail-loud-policy.md) (ADR-0062) | Amends ADR-0004 and extends ADR-0061 to a parameter whose silent failure is expensive: at least four vendors answer HTTP 200 while ignoring or coercing the requested effort, and an unconfigured `kimi-k3` reasons at `max` and returns nothing. An explicit effort is sent in the vendor's exact native form or refused with `LlmError::UnsupportedParameter` before the call; substitution only under an explicit `reasoning_fallback`, with requested and effective values on the response and trace; per-model levels and budget bounds come only from the dated probe transcript (unprobed stays `Unmeasured`). | Accepted 2026-10-22 (Phase 51 plan 13). Shipped across plans 51-01..20; owner decisions at UAT 2026-10-23: Anthropic `Budget(n)` operator-override-only, Gemini 2.5 `Unmeasured`. Conformance across all nine adapters and a 54-combination host grid pin build, load and pre-flight verdicts equal to send time. |
| [Threads and jobs are tenant-visible through the run-read rule](.planning/decisions/0063-thread-and-job-tenant-visibility.md) (ADR-0063) | Amends ADR-0054, which scoped the run routes and deferred the thread routes (Phase 40 D-14, WINDOWS row 58). A thread belongs to the tenant of its latest run (`RunReadScope::permits_thread`), a zero-run thread is Admin-only to read but open to birth, a job belongs to its enqueuing agent id and tenant, a hidden object answers exactly as a missing one, and one role-aware rule (`redact_store_error_for_scope`) hides an unreadable row from a tenant and redacts it for an Admin. No stored thread owner, so `GET /v1/threads` is a bounded over-fetch walk. | Accepted 2026-10-31 (Phase 53 plan 07), shipped across plans 53-01..06; residuals listed in the ADR (submit-on-unused-id oracle, timing, `UnknownSchemaVersion` stays 500, no-op factory). Owner UAT 2026-10-31: WR-01…03 carried as WINDOWS rows 85-87 (⚠️ Revisit before the `v0.11.1` tag). |
| [The unfinished base layer is retired under Option C](.planning/decisions/0067-base-layer-retirement.md) (ADR-0067) | Supersedes corpus rule X-03 for Phase 62 only (decision (a)): ADR-0051, ADR-0059 and ADR-0060 are copied as a shape, never inherited, and no shim is kept apart from one serde read-alias. `Battlefield`'s `FieldName` / `FieldSpec` are the successor concept, not a drop-in replacement, for the base-layer `Field` and `element` (decision (b)); `Field` and `element` are removed, `CollectionType` / `Item` and both versioning services are kept with the review closed, `node_id` becomes `entity_id` with a one-way read-alias, and `ContentListRepository` and `ContentIngestionPort::ingest_content` are deleted with their impls (decisions (c) to (f)). | Accepted -- Phase 62 plan 62-01 (2026-12-07); applied by plans 62-02 to 62-08, Code Conformance measured at plan 62-08 |

**v0.9.0 (Phases 18-21) minted no new ADRs.** Its decisions were recorded as per-phase locked
decisions (`D-xx`) in each phase's `CONTEXT.md`/`DISCUSSION-LOG.md`, now archived under
`.planning/milestones/v0.9.0-phases/`. The four with standing consequences, all applied in the
tree and none contradicted since: the **CodeQL disqualified-advisory posture** (verdict
version-scoped to CodeQL `2.26.3`; the probe fixture and a written re-probe trigger stay in the
tree; `codeql.yml` deliberately not pinned in any ruleset — ✓ Good); **Trusted-Publishing ratchet
order** (prove the OIDC path with a real publish before revoking the standing token — ✓ Good,
exercised live); **registry state over error prose** for publish idempotency (crates.io index as
the source of already-published truth, bounded polling instead of `sleep 20` — ✓ Good, proven by
the rc.3/rc.4 recovery rehearsals); and the **curated-changelog release body with no git-log
fallback** (a missing section fails the release — ✓ Good, proven on `v0.8.1-rc.5`). The
signing/provenance question was examined and **deferred with recorded reasoning**
(`docs/src/appendix/release-automation.md`, naming `actions/attest-build-provenance` as the
future candidate) — Pending.

Six competing-variant pairs are Phase 1's scope (`BattalionConfig`, `BattalionResult`, Formation
minimum Paladin count, temperature validation, the Herald trait signature, and the coverage gate);
all six are recorded above. See `.planning/decisions/` for conventions, the numbering index and the
full ADR text — this table links to each ADR rather than restating it.

**Before this phase, this table was empty by evidence, not by omission — and that emptiness was
itself the corpus's most notable structural finding.** Twelve milestones, eighteen months and 554
requirements produced **not one protected decision** anywhere in the ingested corpus. Every
technical position in the entire history of this project — the workspace decomposition, the port
ownership rules, the feature-flag contract, the auth mechanism, the advisory suppressions, the
licence posture — sat at PRD or DOC precedence and was auto-overridable by the next document that
mentioned it. Three consequences, all observed rather than hypothesised:

- **No LOCKED-vs-LOCKED contradiction was ever possible.** That is why 69 competing variants
  produced **0 blockers** across five runs: there was never a pair of protected positions that
  could collide.
- **Mechanical precedence has already produced at least one architecturally wrong answer** — a PRD
  outranking an Approved-status decision record, with a rule that would reintroduce the exact
  upward dependency that decision removed (ARCH-03(c), variant group 19).
- **The shipped tree is the arbiter by necessity, not preference.** Precedence runs
  **ADR → shipped tree → codebase map → `intel/code-verification.md` → PRD → DOC → checkbox**.

Everything asserted in the ingested PRDs and DOCs is **supersedable** — demonstrated, not
theoretical: run 2 produced eight documented supersessions of run-1 requirements, run 3 produced
eleven more including the entire monolith → workspace path migration, run 4 produced eleven more
still including the corpus's first document-supersedes-document notice, and run 5 produced twelve
more including the first case of **a later run correcting an earlier run's direct code
verification** (see *Superseded but preserved* in `REQUIREMENTS.md`). The first real entries in
this table are expected from Phase 1 (six ADRs, one per competing variant pair), Phase 5 (four
recorded answers), Phase 7 (six more), Phases 9-10 (the RustSec exception set, the licence posture,
the leaf-crate dependency rule, the PDF capability and the `cargo doc` bar), Phase 12 (the advisory
governance schema and the ADR-promotion decision), Phase 13 (the two Milestone 12 seams) and
Phase 14 (the token mechanism).

**Phase 4 entered two protected decisions above** (ADR-0008, the workspace version; ADR-0009, the
workspace Rust edition), ahead of the phases this paragraph originally forecast as their owners.
REL-01/REL-02's own convention — "whichever of Phase 4 / Phase 7 executes first records the answer,
the other applies it" — is why: Phase 4 runs before Phase 7 in the roadmap, so it recorded both
answers itself rather than leaving them at DOC precedence for nine more phases. Phase 7's ARCH-04
and ARCH-03(a) inherit these two rows instead of re-deciding them.

**Amended by Phase 9 (plan 09-07), dated 2026-08-08:** Phase 9 supplied its four forecast entries —
ADR-0024 (the RustSec exception set), ADR-0025 (the licence posture), ADR-0026 (the crates.io
name-collision guard) and ADR-0027 (the `Dockerfile.chef` planner-stage supersession) — all four
above. Of the two-Phase forecast "Phases 9-10 (the RustSec exception set, the licence posture, the
leaf-crate dependency rule, the PDF capability and the `cargo doc` bar)", Phase 9 closed the first
two; the leaf-crate dependency rule, the PDF capability and the `cargo doc` bar remain Phase 10's to
record (HARD-05, HARD-06, HARD-07). The original forecast paragraph above is retained verbatim,
per the amend-at-source convention.

**Eleven ADR candidates now exist, and none is entered here** — doing so would manufacture a locked
decision from a DOC-precedence assertion. The two with a live operational cost come first, and they
are the same subject from two different milestones:

1. **`Milestone_5/Epic_1/decisions/battalion-result-upward-dependency-decision.md`** (run 3) — the
   only decision/options pair in all 263 documents, carrying `Status: Approved`,
   `Decision Date: 2026-05-13`, `Chosen Option: Option A`, a Rationale, a Rejected Options section
   and an implementation checklist. It settles where `PaladinResult`, `StopReason`, `TokenUsage`,
   `RegistryError` and `HandoffError` live, and shipped code implements it. It is manifest-typed
   DOC, so a PRD published two days later outranks it — and that PRD's rule would undo the fix.
   **This is the strongest candidate in the corpus and the one with real consequences if left
   unprotected.**
2. **`Epic_17.5/epic17-5.md`** (run 2) — the CLI belongs in `src/application/cli` because "CLI is
   an input adapter in the application layer, not infrastructure". Also already applied in code,
   also outranked by a PRD that says otherwise.
3. **`Milestone_7/Epic_4/rustsec-remediation-plan.md`** (run 4) — a formal **risk acceptance**:
   two advisories, **owner Platform Security (Milestone 7)**, **review/expiry target 2026-09-30**,
   with compensating controls and required exit evidence. **The only item in all 263 documents
   carrying an expiry date, and the only candidate where not promoting it has an ongoing
   operational cost** — nothing else in `.planning/` will surface that date. Its governing epic
   states the acceptance criteria it satisfies. SEC-01 acts on the drift; promotion is a separate,
   user-owned step.
4. **`Milestone_7/Epic_1/cost-benefit-assessment.md`** (run 4) — a go/defer record with an explicit
   **"Self-Approval (Task 1.6)"** block, a named approver and an approval date of 2026-05-25,
   scoring four candidate extractions on four criteria with measured evidence, issuing four Go
   decisions and fixing an extraction order. Its governing PRD calls it "the authoritative source of
   record for *why* a decision was made". Everything an ADR needs except the type tag.
5. **`Milestone_7/Epic_4/license-compatibility-decision-checklist.md`** (run 4) — a licensing policy
   with a named approver (`DF3NDR`), an approval date (2026-05-28), a 551-package inventory and an
   explicit accept-or-replace decision on MPL-2.0. Contradicted by the shipped manifests → SEC-02.
6. **`Milestone_8/facade-cleanup-RECONCILIATION-2026-06-04.md`** (run 4) — an explicit supersession
   notice carrying `Supersedes (corrects):` two named documents, which then resolved all six of its
   own listed open decisions **in execution rather than by a recorded decision**. The same
   "resolved by outcome" pattern run 3 flagged for the binary-target question → HARD-02.
7. **`Milestone_10/Epic_2/prd-dependency-security-license-compliance.md` FR-1 + §8** (run 5) — the
   **audit-suppression single-source invariant**: exceptions live only in `audit.toml` and
   `deny.toml`, "so the workflow and the config cannot drift", with "no inline advisory-ignore
   flags remain in CI" as a success metric. **The tree violates it today** (SUPPLY-01). Paired with
   candidate 3, this is the promotion with the clearest payoff: together they would make the
   supply-chain posture a gate rather than an observation → SUPPLY-03.
8. **`Milestone_9/Epic_5/prd-user-admin-system-completion.md` §6.1** (run 5) — the
   opaque-bearer-token decision, with rationale (no `jsonwebtoken` dependency, no signing-key
   management, immediate revocation that stateless JWTs cannot do), a rejected alternative, and a
   recorded trade-off about multi-process deployment. **The only decision in the corpus that a
   later milestone contradicts in prose while silently preserving in code** → WEB-01, WEB-02.
9. **`Milestone_9/Epic_4/prd-agent-orchestrator-bridge.md` §6.1** (run 5) — **the cleanest
   ADR-shaped section anywhere in the corpus**: a four-criterion comparison table, a `(CHOSEN)`
   column header, an explicit decision, and the rejected option preserved as a future non-breaking
   enhancement. Everything an ADR needs except the type tag.
10. **`Milestone_12/Epic_1/prd-agent-registry-execution-api.md` §7 + OQ-2** (run 5) — the
    `AgentProvisioner` placement, recorded as a *default* ("keep in `paladin-web`; promote only if
    a second consumer appears") rather than a decision, while two shipped deployment-topology pages
    describe would-be second consumers → ORCH-04(a).
11. **`Deferred-QA-CICD-Completion/DEFERRED_COVERAGE.md`** (run 5) — the coverage deferral record,
    with a named sign-off ("AI Coding Agent (Epic 24 execution), February 14, 2026") and a "Next
    Review: Epic 27 or Epic 28 planning" trigger that was never reached. Weaker than the others: its
    two module paths are stale and its baselines predate Milestone 9 → DEFER-01 … DEFER-03.

Promoting any of these requires re-tagging the source document via `--manifest` and re-running
ingest. **Note that the ingest is closed** — promotion is therefore a deliberate, separate,
user-owned action rather than something a subsequent run will do incidentally.

**`.planning/decisions/PROMOTION.md` now carries the promotion procedure and an explicit owner
phase for all eleven candidates above** — Phase 1 built the mechanism (this file's numbering
scheme, required headings, and supersession rule, plus the worked example at
`.planning/decisions/0005-herald-trait.md`) but promotes none of the eleven itself.

**Milestone v0.10.0 phase-level decisions.** The `D-nn` decisions each phase took are recorded in
their `NN-CONTEXT.md` files under `milestones/v0.10.0-phases/`, not restated here. The ones a later
milestone must honour: the two-officer token model (`Commissary` in, `Treasurer` reserved —
ADR-0049/0050); `paladin-memory` → `paladin-llm` as the workspace's one lateral adapter edge
(Phase 33 D-01/D-03); MSRV 1.88 measured from the `time`/`rmcp` chain, single-sourced in
`workspace.package.rust-version` (Phase 22.1); the tracing-overhead acceptance (Phase 28 D-16/D-37,
`WINDOWS.md` row 35, amended by row 61 at +19.36 %/+16.19 % in Phase 45 — ⚠️ Revisit); single-tenant scoping of the run-inspection routes (Phase 27
WR-03, row 32 — ⚠️ Revisit); the SSE `done` event collapse (Phase 27 D-14 — ⚠️ Revisit); the maintainer
recovery choice for the partial `v0.10.0` publish — option A, a `0.10.1` patch through the same
pipeline with the `v0.10.0` tag left in place (Phase 37.1 D-02 — ✓ Good); and the rule that
sign-off boxes in `.project/v0.10.0/09-program-acceptance-audit.md` are ticked by a human, never an
agent (Phase 29 D-17, Phase 37 D-00a — ✓ Good).

**Phase 47 release decisions (v0.11.0, 2026-10-26).** Recorded in `47-CONTEXT.md` (D-00a..D-14)
and `47-CI-EVIDENCE.md`, not restated in full: the root `[Unreleased]` entry was condensed in
12,000-byte chunks under a byte-identity ledger so the GitHub release body fits its size limit (B-1,
D-08; the maintainer's own read at UAT confirmed no claim was added and no breaking change, security
note or removal dropped — ✓ Good); the `tokio` RUSTSEC advisory that made `cargo deny` red was cleared
by a lockfile pin (B-2); the changelog stamps were redated to the day of the tag; two re-seal rows
the sandbox could not run (`paladin-web`'s 0.9.0 semver baseline build, `make test`) were attributed
to their green CI twins by maintainer decision; the tag was cut on the `main` merge commit per the
two-SHA rule, and the `Coverage` figure was read after the fact through the GitHub job-logs API
rather than inferred (D-00e — ✓ Good). The Codecov upload step's silent failure is a carried
concern (STATE.md *Blockers/Concerns*).

**Milestone v0.11.0 phase-level decisions.** The `D-nn` decisions each phase took are recorded in
their `NN-CONTEXT.md` files under `milestones/v0.11.0-phases/`; the eleven ADRs the milestone
produced (0052-0062) are indexed in `.planning/decisions/` and every one reads `conforms`. The ones
a later milestone must honour, with outcomes: the mid-run enforcement attachment point at the
`WarEngine` superstep boundary and in `PaladinExecutionService` (ADR-0052 — ✓ Good, proven by
Phase 42); derive-on-read ledger balance with superstep-aggregate settlement and i64 nano-unit cost
(ADR-0053 — ✓ Good); tenant-scoped run reads inside each adapter's query, `/v1/threads/*` deferred
(ADR-0054 — ⚠️ Revisit, row 58); RustFS as the dev/test and reference object store (ADR-0055 —
✓ Good); tumbling UTC windows, check-only admission with the accepted same-instant over-admission
race and 2× boundary burst, fail-closed, no role bypass (ADR-0056 — ✓ Good; the race is row 65's
accepted limitation); check-only boundary halt, fork-as-resume, dearest-axis derived agent budget
(ADR-0057 — ✓ Good; worker-dispatched agent runs write no Waypoint, row 64 — ⚠️ Revisit); Cadence
design with the Redis-outage blind spot accepted (ADR-0058 — ✓ Good; A1-A3 blind spot — ⚠️
Revisit); the Phase 44-only X-03 supersession and the Aegis-only fault model (ADR-0059 — ✓ Good);
`Entity<T>` with persisted-JSON read-aliases carved out of the no-shim rule, five base items
retained pending review (ADR-0060 — ✓ Good; ENTITY-04 review — Pending); refuse an explicit
unsupported parameter, omit an auto-selected one visibly (ADR-0061 amending ADR-0004 — ✓ Good);
exact-or-refuse reasoning effort with Anthropic `Budget(n)` override-only and Gemini 2.5
`Unmeasured` (ADR-0062 — ✓ Good; the two waivers — ⚠️ Revisit when the vendors publish bounds). Owner
decisions outside the ADRs: full governance, per-tenant and per-API-key (2026-09-24 — ✓ Good);
ADOPT-01…03 superseded by one web3sec move straight to `v0.11.0` (2026-10-14 — ✓ Good, the
consumer bumps once); the `*Config::new` harmonisation as a registered clean break rather than a
todo (2026-10-18 — ✓ Good); OBS-05's overhead figure accepted rather than met (2026-09-30 — ⚠️
Revisit, the bar stands); Phase 47's one-PR, frozen-`main`, merge-commit tag cut with the
maintainer alone performing the irreversible acts (D-00a..D-14 — ✓ Good, one tag sufficed);
Phase 52's owner decisions, no ADR minted (PD-05-4): the semver gate evaluates at `--release-type
patch` fixed by flag, never inferred from the version delta (the `0.9.0` baseline went blind that way
— ✓ Good, 223 checks); the allowlist gate runs inside the already-required cargo-deny job rather than
the semver job (PD-01-3 — ✓ Good); the ruleset stays at 46 contexts with `Semver Checks (vs v0.11.0)`
required (PD-06-1, confirmed 2026-10-29 — ✓ Good); no CodeQL alert was code-fixed because none of the
31 newly triaged was a genuine leak (✓ Good; alert 54's News API key-in-URL is a Phase 55 candidate);
the release-body guard triggers at the limit but fits to limit-minus-reserve (PD-02-1 — ⚠️ Revisit
after its first live use at the `v0.11.1` tag, D-12). Phase 53's owner decisions outside ADR-0063:
v0.11.1 stays a patch release, every tenant fix additive (53-VERSION-DECISION.md, 223/223 semver
checks at patch for all twelve packages — ✓ Good); the Treasurer boot guard's no-op-factory blind
spot is accepted as a code-review control after an owner read of the shipped wiring (AC-N5, UAT
2026-10-31 — ✓ Good); review warnings WR-01…03 carried as follow-ups (WINDOWS rows 85-87, proposed
owner Phase 55) and WR-04/05 accepted as ADR-0063 residuals (UAT 2026-10-31 — ⚠️ Revisit, the three
rows must close or be waived before the `v0.11.1` tag). Phase 54's owner decisions (no ADR; 54-CONTEXT
D-01…D-18): any `${` in an HTTP API key is refused at config load regardless of `enabled` (D-01/D-02 —
✓ Good, boot refusal proven at process level); the k8s server config is delivered as a Secret, not a
ConfigMap (D-05 — ✓ Good, cluster apply confirmed by the maintainer at UAT 2026-11-01); the version gate
matches four copyable pattern classes with a one-entry per-file exemption list and only checks, never
rewrites (D-07/D-08/D-12 — ✓ Good; ⚠️ Revisit at Phase 58: `make release` does not run it before the
tag, review CR-01); the crate changelog corrections ride a new `[Unreleased]` entry and ADR-0056 is
amended in place (D-13/D-14 — ✓ Good); FIRST-08 reconciled by a dated note rather than padding the
facade snapshot (D-18 — ✓ Good); the provider-key `REPLACE_ME` placeholder in the Secret template
accepted as residual AR-54-03 (UAT 2026-11-01 — ✓ Good, SC1 scope is `http.auth.api_keys[].key`). Phase 56's owner decisions (no ADR; 56-CONTEXT D-01…D-17): the findings log is append-only and
its checker stays out of `check-gates` (D-01/D-03 — ✓ Good, zero deleted lines since seed, 36/36
dispositioned); S1/S2 fixes land in DF-id order with the id in every commit subject (D-06 — ✓ Good);
the web3sec return is triaged only from the relayed verbatim text and the `confirm-triage` choice is
the maintainer's (D-15/D-16 — ✓ Good, P1/P4/P11 confirmed at UAT 2026-11-04); the local coverage walk
passes on integer-truncated same-commit figures (D-17 — ✓ Good, 92.79 % / 92.86 % on a devcontainer,
bare-host path unwalked); DF-18's Quickstart `gpt-4` literal kept at S3 / re-homed to the 109-site
sweep (UAT 2026-11-04 — ⚠️ Revisit: the first copied program exits 1 on a working key until that
todo lands). Phase 57's owner decisions (no ADR minted; ADR-0063 and ADR-0058 amended in place; 57-CONTEXT D-01…D-43, PD-nn plan decisions): a thread's owner is its earliest attributed run, read through one defaulted `RunRepositoryPort::owner_run_for_thread` single-row method, additive so `v0.11.1` stays a patch (option-a, D-02 — ✓ Good, a later Admin or scheduled run never moves a thread; 56 `thread_controller` tests, three adapters); the review-disposition register is gated by `scripts/check-review-dispositions.sh`, which derives every expected id from the archived `NN-REVIEW.md` headings and never from the register, kept manual and outside `check-gates` (D-11/D-12 — ✓ Good, 0 failures over 51 findings; ⚠️ Revisit: 57-REVIEW WR-02, it accepts a non-evidence pointer as a closed row); the live findings the sweep turned up were triaged option-a — seven correctness/security items fixed in phase (WINDOWS rows 94-100) and eight other-class items waived with owner, revisit and basis (rows 101-108) (D-14 — ✓ Good, `open_count: 0` on 108 rows); RUSTSEC-2026-0429 joins the three `zip 3.0.0` exceptions under the same compensating control, the lift deferred to the utoipa 6 migration because `utoipa-swagger-ui` 10.0.2 also requires `utoipa ^6`, all four re-dated to 2027-03-31 (D-30/D-31/PD-01-2 — ✓ Good, `make security` exit 0); the Phase 40 judgment-tier read is the owner's blanket `confirm all` over 26 rows with the test/code split derived from evidence as 13/7, not copied from D-20 (D-20…D-22 — ✓ Good); an empty operator-webhook secret is treated as absent with one boot warning and nothing refused (PD-05-3 — ⚠️ Revisit: 57-REVIEW WR-01, an empty `APP_TREASURER_ALLOWANCE_WEBHOOK_SECRET` silently wipes a YAML-configured secret, carried to Phase 58); the worker emits its terminal event only after the durable write and ack, and a failed second write on the success arm nacks with a 1 s delay (PD-13-2/PD-13-3 — ⚠️ Revisit: 57-REVIEW CR-01, the run's outcome is lost when only the second write fails, carried to Phase 58); the node-cache fence marker is capped at clamp(2 × entry ttl, 5 min, 30 min) rather than lengthening the counter (PD-16-1 — ✓ Good; residual EA-57-20, a holder more than 28 minutes late can still outlive the counter). Phase 58's owner decisions (no ADR; the Phase 47 release
rules D-00a…D-00s carried as locked, 58-CONTEXT D-01…D-17, the maintainer's 58-05 and 58-10
answers recorded verbatim in `58-CI-EVIDENCE.md`): one release PR from `claude/laughing-dirac-e0h2ax`
with `main` frozen at `8b23cb4c5` until it merged, the merge commit as the tag target and the
`release` label applied once after the bump push (D-01…D-03 — ✓ Good, tag equal to
`merge_commit_sha`, not merely a descendant); one disposition register with three verdicts and a
dated todo per re-home, `DATE=2026-11-09` (D-06/D-09 — ✓ Good, 135 rows / 0 failures, 41 todos;
⚠️ Revisit: the same recheck date for all 41 is a backlog the next roadmap must plan first);
`FLAKE=named-rerun` — exactly one re-run, only for the named `treasury_spend` failure, never in
`release.yml` (amends D-00j — ✓ Good, 0/40 local failures and the flake filed as a todo);
`WORDING=pointer-list` for the §11.8 consumer statement (D-10 — ✓ Good; ⚠️ Revisit: 58-REVIEW WR-02,
"without changing source" is a compile-time truth with a runtime round-trip caveat stated in
M-B-50/51); `KEY=rotated:2026-11-05` and `PURGE=none` — the literal stays in history, no
force-push of `main` (R-84 fixed / R-85 waived on the maintainer's statement — ✓ Good, recorded as
not re-provable); 56 WR-03/04/09 and R-95 fixed before the tag through inserted plans 58-15/58-16
rather than re-homed (D-07 amended twice — ✓ Good, `skip_serializing` with no serde default, a
redacting `Debug`, M-B-48…M-B-52); `CODEQL=dismiss-now` for the eight F-58-08
`rust/cleartext-logging` alerts, the platform dismissal the maintainer's act (✓ Good, governed rows
in `CODEQL-DISMISSALS.md`; the CodeQL advisory-only posture unchanged); `AUDIT=validate-first` —
Phases 54 and 56 validated by a planning-only Nyquist audit so the milestone audit could read
`passed` (✓ Good, recorded as planning-only, no human signature claimed); the SDK smoke treated as a
tag precondition rather than a merge context and fixed CI-side (58-01 — ✓ Good); `check-doc-models`
landed with the DF-18 sweep in the release phase rather than at Phase 56 UAT (58-03 — ✓ Good, 116
sites; ⚠️ Revisit the deferral habit, v0.11.1 retrospective lesson 5). The Phase 52 PD-02-1
release-body guard's first live use at the `v0.11.1` tag: a 17,049-character body against the
125,000 limit, no fit triggered — the guard is proven only by its harness so far (— Pending).
Phase 53's rows 85-87 closed in Phase 57 (57-02/57-03, option-a earliest-attributed-run owner) —
the ⚠️ Revisit above is resolved. The v0.11.1 milestone decisions taken at open (2026-10-27 —
Responses API out, `${VAR}` refused at boot, research skipped, patch bump unless a security fix
forced a break) all held: ✓ Good, the milestone shipped as a patch with no feature item.

## Evolution

This document evolves at phase transitions and milestone boundaries.

**After each phase transition** (via `/gsd-transition`):

1. Requirements invalidated? → Move to Out of Scope with reason
2. Requirements validated? → Move to Validated with phase reference
3. New requirements emerged? → Add to Active
4. Decisions to log? → Add to Key Decisions
5. "What This Is" still accurate? → Update if drifted

**After each milestone** (via `/gsd-complete-milestone`):

1. Full review of all sections
2. Core Value check — still the right priority?
3. Audit Out of Scope — reasons still valid?
4. Update Context with current state

---
*Last updated: 2026-12-15 after **Phase 68: Local Embeddings (PR #68)** completed and verified — 9 plans;
EMBED-01..10. The local ONNX embedder sits behind `local-embeddings` (off by default, not in `full`,
Linux x86_64 only); every setup failure is a typed permanent error; `Embedding` gained `truncated`
and is `#[non_exhaustive]`. UAT 2/2 passed on `68-HUMAN-EVIDENCE.md`: real-weights run with all five
ignored tests green, token counts equal to the reference tokenizer, cosine 1.000000 against
`sentence-transformers`, no outbound connect over the 150-second hold; `Coverage` 93.33 % on the
push run for `1ecad0f2` (no phase PR was open). The evidence run was executed by an AI agent in the
owner's devcontainer and accepted by the owner on review. `68-SECURITY.md`: 24 threats, 0 open.
Carried forward: the TOCTOU residual on the runtime library (T-68-12), Sanctum embedder identity
documented but not enforced (D-07), and the evidence file's corrections to runbook steps 4 and 8.
Next: Phase 69 Credential & Config Hygiene.*

*Last updated: 2026-12-14 after **Phase 67: Model Registry, Pricing & Reasoning Budget** completed and
verified — 19 plans; MODEL-01..MODEL-05 and REASON-08..REASON-10 validated (VERIFICATION 5/5 `passed`,
8/8 requirement IDs). An unpriced model named by a workflow graph is now refused with 422
`model_unpriced` at run admission and at assistant create/publish when a Treasurer ceiling is active
(reported once, never refused, without one); the boot warning enumerates stored workflow assistants'
node models and the warn-once set is shared between boot and settle time through the additive
`paladin_llm::pricing::claim_unpriced_model_warning`. An operator reasoning-budget policy
(`ignore`/`warn`/`refuse`/opt-in `raise`, with a floor, at provider and per-model level) runs on all
eleven wires and is inert by default; an explicit `max_tokens` is never lowered and never raised unless
`raise` is set. An empty completion caused by reasoning now names the effort, `reasoning_tokens` and
the cap. Every default moved from the retired `gpt-4` to the served `gpt-4o-mini`, and the model-id
gate now enforces registry membership over docs, examples and non-test Rust (807 files). The docs
explain the OpenAI compiled 4096 default and how to budget a reasoning model; the three vendor quotes
in them were supplied by the owner at the D-08 checkpoint, not fetched in the build environment. Final
tree: `make test` 6,044 and a full-workspace `cargo test` 9,796 passed / 0 failed, workspace clippy,
semver, `make security` and API-surface (4,346 items) green. Not run in the build environment: the 82%
coverage floor (left to CI's `coverage` job) and `benches/config_benchmarks.rs` (needs the gitignored
`config.yml`). Code review advisory: 0 critical / 4 warning (WR-01 unbounded `warn` log volume once 256
distinct (model, cap) pairs are seen, WR-02 admin create/publish traffic can fill the shared warn-once
set, WR-03 and WR-04 gate scan scope and a fail-open seeded-block parser) / 5 info, none breaking a
success criterion. Next: Phase 68 Local Embeddings (PR #68).*

*Last updated: 2026-12-12 after **Phase 66: OpenAI Responses Wire** completed and verified — 23 plans
(16 + 7 gap closure); PROV-05 and RESP-01..RESP-10 validated (re-VERIFICATION 11/11 `passed`, RESP-09
by recorded owner override D-22 `fail-closed`, 2026-12-12: no pro price rows seeded, pro ids refused
under a Treasurer ceiling until an operator adds a row). Pro-tier ids (gpt-5.5-pro, gpt-5.4-pro,
gpt-5.2-pro) run over `/responses` through `OpenAIAdapter` with `store:false`, usage settled once, and
chat requests byte-identical. Gap closure: a dated served snapshot is priced from its undated row;
a Responses call cut in flight by any timer (adapter, legacy Aegis attempt, superstep engine, the
execution-service wall clock and its vision twin) is never re-sent, via the new
`paladin_ports::output::spend_scope` send-in-flight guard; `VisionError` gains `PostSendFailure` and is
now `#[non_exhaustive]` (owner choice `variant-non-exhaustive`, registered 0.12.0 break). Final tree:
every gate green, `cargo test --workspace` 8,265 passed / 0 failed. Code review advisory: 0 critical /
1 warning (WR-01, a request-build failure classed `InvalidPrompt`, no re-send risk) / 3 info; WR-02 and
WR-03 deferred as ruled. Next: Phase 67 Model Registry, Pricing & Reasoning Budget.*

*Last updated: 2026-12-10 after **Phase 65: z.ai Full Provider** completed and verified — 12 plans;
ZAI-01..ZAI-06 validated (VERIFICATION 5/5 `passed`, SC5 by recorded owner override on the
quota-body clause; UAT 2/2; SECURITY 41/41 closed, 3 accepted risks). z.ai is configured through an
`llm.zai` block (`LlmConfig.zai`, the deliberate 0.12.0 semver break, registered in MIGRATION 12.2 with
a crate-wide `constructible_struct_adds_field` allow for paladin-llm only, retired at the 0.12.0
re-pin), joins the provider swap matrix, maps `sensitive` and `model_context_window_exceeded`
explicitly, and splits 429 quota/balance walls (`UsageLimitExceeded`, ignored by Cadence) from
transient rate limits. A dated 140-call owner-run probe (2026-12-09, ADR-0061) seeded `seeded::ZAI`
for glm-5..glm-5.4 and the effort profile; default model is now `glm-5.4` by owner choice. The probe
drew no 429, so the 14-code quota mapping stays owner-accepted unverified. Code review advisory:
0 critical / 2 warnings — WR-01 (empty context-window / network_error finishes lose their name in the
`EmptyCompletion` detail) and WR-02 (config.example.yml billing sentence wider than docs.z.ai) were
accepted by the owner at UAT, not fixed. Next: Phase 66 OpenAI Responses wire.*

*Last updated: 2026-12-09 after **Phase 64: utoipa Trio & Advisory Register Close-Out** completed and
verified — 7 plans; SEC-13, SEC-14, SEC-15, SEC-16, SEC-17, SEC-19 and SEC-20 validated (VERIFICATION
5/5 `passed`, UAT 2/2, SECURITY 28/28 closed). `paladin-web` moved to `utoipa` 6 / `utoipa-axum` 0.3 /
`utoipa-swagger-ui` 10 with the `openapi.json` diff measured and classified (`64-SPEC-DIFF.md`); `zip`
is at 9.4.1 and its six exception rows are retired. Lockfile bumps cleared the `event-listener`,
`rustix` and `scc` unsound warnings (`bae2cdb`) and `serde_with` went to 3.21.0 (`65d8252`);
`make security` now fails on unsound advisories. SEC-16 took the D-11 fallback: `chrono-tz` is carried
under the governed RUSTSEC-2026-0555 exception (review 2027-06-30) because the D-09 gate could not be
measured (croner-rust tracker HTTP 403), not because a `croner` 5 + `jiff` spike failed; the owner
accepted that basis. Phases 60-64 merged to `main` in PR #71 (`d7b3bcb`) and the owner confirmed OSV
alerts 23, 24 and 25 closed. The stale `check-migration-allowlist_test.sh` carried from Phase 62 is
fixed (`9936a26`, 51/51). Code review advisory: 0 critical / 2 warnings. Carried over: 13 CodeQL
alerts raised on PR #71 (advisory-only, triaged as false positives) are open on `main` with no
`CODEQL-DISMISSALS.md` rows yet. Next: Phase 65 z.ai full provider.*

*Last updated: 2026-12-08 after **Phase 63: sqlx 0.9 & MSRV 1.94** completed and verified — 6 plans;
SEC-10, SEC-11 and SEC-12 validated (VERIFICATION 7/7 `passed`, SC2 floor wording accepted by override
per D-16). One atomic commit (`5484bfc`) moved the workspace to sqlx 0.9.1 and MSRV 1.94, floored
`libsqlite3-sys` at >= 0.39.0 behind a `cargo-deny` ban, dropped `rsa` and retired RUSTSEC-2026-0459 and
RUSTSEC-2023-0071. Genuine sqlx 0.8.6 fixtures for every SQLite migrator open unchanged under 0.9; the
D-02 writer contract and every guard were seen red (`63-NEGATIVE-RUNS.md`). Docker builds, Postgres on
`postgres:16-alpine` and the `mysql:8.0` TLS matrix were owner-measured at `c0551e8`. Code review
advisory: 0 critical / 4 warnings (WR-01: TLS guidance names `ssl-mode=required`, which does not verify
the server certificate). Carried over: the stale `check-migration-allowlist_test.sh` (2/51, Phase 62).
Next: Phase 64 utoipa trio & advisory register close-out.*

*Last updated: 2026-12-07 after **Phase 62: Base-Layer Retirement** completed and verified — 8 plans;
ENTITY-06, ENTITY-07 and ENTITY-08 validated (VERIFICATION 13/13 `passed`). ADR-0067 records Option C
and supersedes X-03 for this phase's listed removals only: `Field<T>` and `element` retired from
`paladin-ai-core`, `CollectionType` / `Item` and both versioning services kept with the review
closed, `node_id` renamed to `entity_id` on the `FieldVersion*` types (serde read-alias), and
`ContentListRepository` plus `ContentIngestionPort::ingest_content` deleted with their impls. MIGRATION
12.2 register (9 Y / 3 N rows) and allowlist measured with `cargo-semver-checks` 0.50.0; rename guard
extended with rules 6-8. Code review advisory: 0 critical / 3 warnings (crate-wide semver allows until
the 0.12.0 re-pin; guard bypass shapes; rule 7 silent skips). Coverage floor and CI Semver Checks are
CI-only. Next: Phase 63 sqlx 0.9 & MSRV 1.94.*

*Last updated: 2026-12-07 after **Phase 61: Durable-Runtime Correctness** completed and verified —
9 plans; FIXES-04, FIXES-07 to FIXES-12 validated; UAT 3/3 (owner accepted the D-18 reading of
criterion 1 as a recorded override; Build & Test (cli), Semver Checks, Postgres contract suite and
Coverage green on CI); SECURITY.md 40/40 register rows closed (9 accepted). `serde_json` moved to
1.0.157 in the lockfile for RUSTSEC-2026-0649 and -0650, published during verification. Next:
Phase 62 Base-Layer Retirement.*

*Last updated: 2026-12-04 after **Phase 60: rmcp 3 Migration** completed and verified — 4 plans;
SEC-07, SEC-08, SEC-09 validated; UAT 1/1 (CI MSRV 1.88 job green), SECURITY.md 17/17 threats
closed (3 accepted, 1 transferred: `MCPStreamableHttpAdapter` derived `Debug` follow-up). Next:
Phase 61 Durable-Runtime Correctness.*

*Last updated: 2026-11-07 after the **v0.11.1 "Dogfood Cleanup" milestone close** (Phases 52-58,
84 plans, 172 tasks, 52/53 requirements — FIXES-04 re-homed to the next minor; audit **`passed`**,
0 gaps, `tech_debt: []`; one tag `v0.11.1` on `251303bcd`, 12/12 crates at `0.11.1`, coverage
92.86 %). Full PROJECT.md review: "What This Is" amended (the `0.11.1` patch posture, tenant
isolation to threads/forks/cancels/jobs, boot refusals, credential-free logs and `Debug`, the
version-string and model-id gates); Core Value unchanged; Business Context absent; "Crate release"
added to Validated under the shipped v0.11.1 heading; *Current Milestone* moved to *Previous
Milestone* in a `<details>` block and *Next Milestone: not yet defined* opened; Active reset to
undecided candidates; Out of Scope audited (nothing reopened); Context stamped; Phase 58's owner
decisions added to Key Decisions with outcomes and the Phase 53 rows 85-87 revisit resolved.
Archived under `milestones/v0.11.1-*`; `REQUIREMENTS.md` removed. Next: `/gsd-new-milestone` —
new phases start at Phase 59.*

---
*Last updated: 2026-11-05 after **Phase 57: Register Hygiene Close-Out** completed and verified — 16
plans (11 planned, 5 gap-closure fix plans added from the 57-10 triage), REG-01…06; verification
`passed` 5/5 criteria, 6/6 requirements; `WINDOWS.md` `open_count: 0` (108 rows, 55 fixed, 53
waived), review register 43 closed / 8 waived / 0 open, `make security` green with the four `zip`
exceptions re-dated to 2027-03-31, `make test` 5593/0, 14 suites. "Register hygiene close-out"
moved to Validated; ADR-0063 amended, no new ADR. Code review non-blocking: CR-01, WR-01, WR-02
carried to Phase 58. Next: Phase 58.*

*Last updated: 2026-11-04 after **Phase 56: Dogfood Findings** completed and verified — 14 plans,
DOGF-01…06; verification `passed` 11/11, UAT 4/4 (DF-18 S3 accepted, devcontainer coverage walk
accepted for DOGF-05, P1/P4/P11 confirmed, keyed-walk evidence confirmed), security 0 open (70
threats, 5 accepted; one out-of-register finding escalated: a tracked `sk-proj-…` literal in
`.project/…/LIVE_API_TESTS_FIX.md`). Every `DF-nn` dispositioned, the seven S1/S2 fixed and
regression-tested, the startup log and config `Debug` no longer print credentials. "Dogfood
findings" moved to Validated; no new ADR. Next: Phase 57.*

*Last updated: 2026-11-02 after **Phase 55: Correctness Fixes, Test Hygiene & Lint Bar** completed and
verified — 13 plans, 12 of 13 requirements satisfied and FIXES-04 re-homed to the next minor (D-05);
verification `passed` 5/5; code review 0 critical / 3 warnings, all three fixed over five fix
iterations (the stub-panic gate hardened against renamed, macro-built, `include!`-loaded and
`#[path]`-moved stubs). Nothing reachable in a published crate panics from an unfinished stub, and the
test suite and lint/rustdoc bars are hermetic and warning-free. "Correctness fixes, test hygiene and
lint bar" moved to Validated; ADR-0033 amended, no new ADR. Next: Phase 56.*

*Last updated: 2026-11-01 after **Phase 54: First-Run Usability** completed and verified — 9 plans,
FIRST-01…09 (FIRST-08 reconciled under D-18); verification `passed` 5/5, UAT 3/3 (WR-02 accepted, kind
apply and compose first-run checked by the maintainer), security 0 open (32 threats, 3 accepted). A
copied example can no longer load a placeholder as a credential, every install snippet and version line
reads 0.11.0 and `check-version-strings.sh` keeps it so in `make check-gates` and CI. "First-run
usability" moved from Active to Validated; no ADR minted. CR-01 (pre-tag gate run) carried to Phase 58.
Next: Phase 55.*

---
*Last updated: 2026-10-31 after **Phase 53: Tenant Isolation Closure** completed and verified — the
milestone's only S1 cluster (8 plans, TENANT-03…10; verification `passed` 5/5 roadmap criteria and
25/25 SPEC criteria, UAT 2/2, security 0 open). A tenant can no longer list, read, run against, fork,
cancel or poll another tenant's threads, runs or jobs, and a configured Treasurer can no longer be
silently dropped by worker-pool wiring. ADR-0063 minted; v0.11.1 stays a patch. "Tenant isolation
closure" moved from Active to Validated; WINDOWS rows 85-87 opened for review warnings WR-01…03.
Next: Phase 54.*

---
*Last updated: 2026-10-30 after **Phase 52: CI & Release Pipeline Repair** completed and verified —
the first v0.11.1 phase (8 plans, CIREL-01…07 and 09; verification `passed` 5/5, UAT 3/3, security 0
open). The gates every later phase runs under are now armed: semver against `0.11.0` at patch with a
zero-check tripwire and a required context, the allows gone, allowlist/dry-run/E2E before merge, the
release-body cap fixed, CodeQL triaged, issue #41 closed. "Release-process and CI repair" moved from
Active to Validated; five owner decisions logged (no ADR). PR #61 merged to `main` on 2026-10-30
(`84686acfb`); still ahead: the guard's first live run at the `v0.11.1` tag. Next: Phase 53.*

---
*Last updated: 2026-10-27 after the **v0.11.0 "Treasurer Spend Governance" milestone close**
(Phases 38-51, 174 plans, 281 tasks, 63/66 requirements — ADOPT-01…03 superseded; audit
`tech_debt`, 0 gaps; one tag `v0.11.0` on `70657919`, 12/12 crates at `0.11.0`, coverage 92.74 %).
Full PROJECT.md review: "What This Is" amended (nine providers, the Treasurer, Cadence, `Entity<T>`,
RustFS); Core Value unchanged; Business Context absent; sixteen shipped requirement groups moved to
Validated; Active reset to undecided candidates for the next milestone; Out of Scope audited with
the Treasurer reservation and the FUT-08/09/10 non-goals amended in place; Context stamped; eleven
ADRs and five owner decisions added to Key Decisions with outcomes. Archived under
`milestones/v0.11.0-*`; `REQUIREMENTS.md` removed. Next: `/gsd-new-milestone` — new phases start
at Phase 52.*

---
*Last updated: 2026-10-26 after **Phase 47: v0.11.0 Crate Release** completed and verified —
SHIP-07 validated (REQUIREMENTS.md traceability Complete); 10/10 plans in 10 sequential waves;
verification `passed`, UAT 2/2 (the maintainer's B-1 condensation read; `Coverage` on merge commit
`70657919` `Lines: 167104/180183 = 92.74%` vs the 82 % floor, read through the job-logs API);
`v0.11.0` tagged on the PR #59 merge commit, 12 crates live through Trusted Publishing. No
requirement invalidated or emerged; "What This Is" unchanged. All 15 phases of milestone v0.11.0 are
complete: next, merge PR #60, then `/gsd-audit-milestone v0.11.0` and `/gsd-complete-milestone
v0.11.0`.*

*Last updated: 2026-10-24 after **Phase 46: Docs Currency & Hygiene** completed and verified —
CURR-22..25 validated (REQUIREMENTS.md traceability Complete); 14/14 plans in 6 waves; verification
`passed` 4/4; code review 0 critical / 3 warning / 5 info; STATE advanced to Phase 47.*

*Last updated: 2026-10-23 after **Phase 51: Adjustable Reasoning Effort** completed and verified —
REASON-01..07 validated (REQUIREMENTS.md traceability Complete); 20/20 plans (six gap-closure plans
51-15..20 after the first verification found 5/7); verification `passed` 7/7, UAT 3/3 (CI run
39966896232 Coverage 92.73 % lines vs the 82 % floor; two inline hook fixes en route: private rustdoc
links in `check_reasoning` docs, and the pre-push API-surface hook now routed through `make api-surface`
so it carries the nightly toolchain pin), security 61/61 closed; ADR-0062 added to Key Decisions. Owner
decisions: Anthropic `Budget(n)` stays operator-override-only; Gemini 2.5 ids stay `Unmeasured`. No
requirement invalidated or emerged; "What This Is" unchanged. Open follow-ups: `51-REVIEW.md` (0 critical,
2 warnings, 4 info) and `/gsd-validate-phase 51` (VALIDATION.md still `draft`). Next: `/gsd-discuss-phase 46`.*

---
*Last updated: 2026-10-20 after **Phase 50.1: Consumer-Surface Readiness for v0.11.0** completed and
verified — SURFACE-01..06 validated (REQUIREMENTS.md traceability Complete); 9/9 plans; verification
`passed` 6/6, UAT 1/1 (owner chose fix-before-tag for review findings WR-01..03), security 30/30
closed; the WR-03 base-URL scheme tightening recorded in CHANGELOG and MIGRATION §9.8. No new ADR
(seeding stays under ADR-0061's rule); no requirement invalidated or emerged; "What This Is"
unchanged. Next: `/gsd-discuss-phase 51`.*

---
*Last updated: 2026-10-19 after **Phase 50.1: Consumer-Surface Readiness for v0.11.0** was inserted
after the Phase 50 seal and before Phase 51, from the fourth web3sec handoff of 2026-10-18
(`50.1-HANDOFF-web3sec-consumer-surface.md`, filed verbatim). SURFACE-01..06 minted (forty-first
prefix); the handoff's six asks re-verified on `a1128fc1` — five hold as written, the sixth
(seeding `claude-opus-4-8` / `deepseek-v4-pro` from listing rows) conflicts with the
"measured end to end" seed rule and is raised as decision D-E beside the handoff's D-A..D-D.
Phase 51 now depends on 50.1 for the harmonised `*Config::new` shape. Next:
`/gsd-discuss-phase 50.1`.*

---
*Last updated: 2026-10-19 after **Phase 50: Provider Parity & Configuration-Driven Model Swap**
completed and re-verified — nine-provider config-only swap with build-time refusal by name
(ADR-0061), per-model profile registry, config-driven construction and facade exports, response/error
parity with vendor-total reconciliation and billed failures settled to the ledger, per-hop fallback
models, 52-case swap matrix and 20-case conformance suite, live smoke and the "Switching providers"
page. 32/32 plans: gap-closure plan 50-32 closed review finding WR-03 (a hopped-past fallback bill
is priced against its own model and counted into the attempt scope at the hop, exactly once; WINDOWS
row 78). Re-verification `passed` 14/14 on `e45abf77` (the one gap found, SC6's `make security`, was
closed the same day by the owner-accepted exception for RUSTSEC-2026-0367/0368/0369 on `zip 3.0.0`,
a build-only dependency of `utoipa-swagger-ui` with no upstream fix, registered in
`SECURITY-EXCEPTIONS.md`); UAT 14/14; security verified; Nyquist validated; code review iteration 3
0 critical / 0 warning / 4 info; post-merge gates green except the ledgered WINDOWS row 73 pair;
`make api-surface` unchanged. Next: `/gsd-discuss-phase 51`.*

---
*Last updated: 2026-10-14 after **Phase 48: Base Entity Rename** completed and verified — the
base-layer wrapper `paladin_core::base::entity::node::Node<T>` is `Entity<T>` with payload field
`data`; `Paladin`, `Council`, `Grove`, `User`, `Log`, `ContentItem` and `PromptItem` are built on it
and pre-rename JSON (Citadel snapshots, stored Paladins) still loads through serde read-aliases
(ENTITY-01). `Node<T>` and `base::entity::node` are gone as a clean break under ADR-0060's
Phase-48-only X-03 supersession, `NodeVersion*` is `EntityVersion*`, the duplicate `Paladin` alias and
the citadel placeholder types are unified (ENTITY-02, ENTITY-03); `Field`, `Collection`, `Element`
and the two versioning services are retained pending the content/general-data review, with the
`Entity<T>::version` contract stated in rustdoc (ENTITY-04); the graph vocabulary is byte-for-byte
untouched and `tests/entity_rename_guard.rs` pins both the freeze and the absence of the old paths
(ENTITY-05). Verification `passed` 5/5; UAT 3/3 (CI green after the 2ad9fa6 guard fix, `make
security` clean, 82 % coverage floor held); security verified (0 open); Nyquist validated; code
review 10/10 fixed. Next: `/gsd-discuss-phase 46` — its MIGRATION.md guide carries the §9.2 rows.*

---
*Last updated: 2026-10-11 after **Phase 44: Legacy Clean-Break Removal** completed and verified --
the legacy Battalion `RetryPolicy` / `ErrorStrategy` / name-plus-text `NodeError`, the per-pattern
whole-run timeouts and `PaladinError::LlmError(String)` are gone (LEGACY-01..04). Formation, Phalanx,
Campaign and Conclave bound each Paladin attempt through one crate-private Aegis runner;
`BattalionResult.node_errors` is the structured `node_error::NodeError` (44-06 checkpoint option-a,
node_id = Paladin name); the Conclave and the circuit breaker classify by `transience()` only.
ADR-0059 supersedes X-03 for Phase 44 only and conforms; every break has a MIGRATION.md 9.1/9.2 row
and measured allowlist entries; `tests/legacy_removal_guard.rs` pins the removals. Verification
`passed` 4/4 with 0 gaps; code review 0 critical / 5 warnings, all advisory (notably WR-02:
`Phalanx::with_max_concurrency(0)` can now hang, fix before the Phase 47 publish). A possible
Phase 44.1 renaming the `Node<T>` entity envelope to `Entity<T>` is under consideration. Phase 41
awaits 4 human UAT tests. Next: `/gsd-secure-phase 44`, then `/gsd-discuss-phase 46`.*

---
*Last updated: 2026-10-09 after **Phase 43: Rate Pacing** completed and verified — the Treasurer's
pacing half: the `CadencePort` and its in-process, Redis and resilient adapters, the gate-not-retry
`CadenceLlmAdapter` at every server composition root with every provider's first 429 surfaced and
typed (PACE-01, PACE-02), fleet pacing through server-clock Lua (PACE-03), the stampede lock with
fencing tokens in the `WarEngine` (PACE-04) and degraded-mode pacing that never leaves a run
unpaced (PACE-05); ADR-0058; verification `passed` 5/5 with 0 gaps; OpenAI header names by
operator attestation. Next: `/gsd-secure-phase 43`, then `/gsd-discuss-phase 44`.*

---
*Last updated: 2026-09-30 after **Phase 40: Tenant Identity & Run-Read Scoping** verified and
sealed (out of sequence, after Phase 45): every API key maps to a tenant and `Principal` carries
`tenant_id` (TENANT-01); every run records its submitting principal and the ledger scope derives
from that attribution (TENANT-02); `GET /runs` and every `/runs/{id}*` read route go through the
single `load_visible_run` gate with a 404 for foreign runs and an Admin bypass (PLAT-07, ADR-0054);
the `Principal` break is registered in MIGRATION.md §9.2 and the semver allowlist. UAT 5/5 — test 4
(CI-only evidence) unblocked by Phase 45's RustFS swap, ci.yml run 478 green; 40-SECURITY.md 26/26
closed; code-review WR-01..WR-04 fixed. Thread-route scoping stays deferred as WINDOWS.md row 58
(owner Phase 41 or a v0.11 hygiene phase). Next: `/gsd-plan-phase 41`.*

*Last updated: 2026-09-30 after **Phase 45: RustFS Swap & Platform/Observability Deviations**
completed — resequenced ahead of Phases 41-44: `rustfs/rustfs:1.0.0` in every live configuration
with the `FileStoragePort` contract suite green in CI (STORE-01..03, ADR-0055), legacy
`Runnable::Agent` runs emitting SSE and webhooks (PLAT-08, row 31 closed), tracing overhead
re-measured at +19.36 % / +16.19 % and accepted (OBS-05, row 61 waived); verification `passed`,
UAT 5/5, security 31/31 closed. Active bullets annotated; next `/gsd-verify-work 40` then Phase 41.*

*Last updated: 2026-09-28 after **Phase 39: Spend Ledger** completed — the second v0.11.0 phase:
`TreasuryLedgerPort` with in-memory, SQLite and Postgres adapters under one contract suite, the `007`
migrations, race-proof reserve and idempotent settle, production settle writers on both run paths,
`paladin-cli treasury spend` and ledger-derived HTTP cost; verification `passed` 4/4, LEDGR-01..04
complete.*

*Last updated: 2026-09-26 after **Phase 38: Design Seams & Pricing/Cost Producer** completed —
the first v0.11.0 phase: ADR-0052/ADR-0053 recorded, the `treasurer:` price table, the `Cost`
fixed-point arithmetic, the `PricingLlmAdapter` decorator on both run paths, cost carriers on the
response/result/trace types, herald currency rendering and the `ExecutionMetadata` producer
shipped; verification `passed` 4/4, one code-review critical fixed in-phase.*

*Last updated: 2026-09-01 after **milestone v0.10.0 "Durable Agent Execution Runtime" started** —
scope taken from the approved design corpus in `.project/v0.10.0/` (program overview, seven epic
PRDs `ENG`/`CF`/`HITL`/`FT`/`RT`/`PLAT`/`OBS` carrying ~135 FRs, traceability matrix). 44 active
requirements minted across eight categories in a fresh `.planning/REQUIREMENTS.md`; new phases
start at Phase 22. Domain research skipped by recorded decision: the PRD corpus is itself the
design/research artifact, complete with test plans, acceptance criteria and a gap-analysis
traceability matrix. One PRD-vs-tree conflict recorded at scope time (RT-FR-20…22 provider
adapters already shipped in v0.8.0 — scoped as conformance close-out, not greenfield).*

---
*Last updated: 2026-09-01 after the **v0.9.0 "Security Tooling" milestone close** (Phases 18-21,
25 plans, 20/20 requirements, 240 commits `48ac11a5..3957d701`, 2026-08-24 → 2026-09-01). Audit
`tech_debt`, 0 blockers, 5 debt items with owners; every declared human-verification backstop
closed by recorded UAT before the close. Closeout type `override_closeout` on the strength of one
acknowledged open artifact (the user-owned coverage-reproduction todo), not any unverified phase.
Archived: `milestones/v0.9.0-ROADMAP.md`, `v0.9.0-REQUIREMENTS.md`, `v0.9.0-MILESTONE-AUDIT.md`,
`v0.9.0-phases/`. No git tag cut (main-only tag enforcement; closed on `chore/21-close`). Next:
`/gsd-new-milestone` — new phases start at Phase 22.*

---
*Last updated: 2026-09-01 after **Phase 21: Release Artifacts — Curated Release Notes and Attached
Distributables** completed and verified — the final phase of v0.9.0 Security Tooling. The release
body is now the curated `CHANGELOG.md` section (missing section fails, no git-log fallback); all
three declared binaries build under explicit features with existence asserts; the image is bound to
the release by immutable digest; checksums verify in one command; the archived-actions/`upload_url`
era is removed; and the whole path was proven live on throwaway tag `v0.8.1-rc.5` (run 33436573814,
all 12 jobs green) with both residual items closed by human UAT (out-of-band pull-by-digest;
`paladin-cli` executed from the released archive). ARTIFACT-01 … ARTIFACT-06 complete — v0.9.0 is
20/20 requirements. Signing/provenance examined and deferred with recorded reasoning
(`docs/src/appendix/release-automation.md`). Milestone close-out is the next step.*

---
*Last updated: 2026-08-24 after **Phase 16: Documentation Currency & the Architecture Gap**
completed and verified — 14 plans across 6 waves, all four requirements (DOCS-01 … DOCS-04) closed,
`16-VERIFICATION.md` `passed` on its second pass at 4/4 must-haves. This phase closed the **last
open checkbox count in the ingest corpus**. Its finding is worth recording because it reframes what
"documentation currency" meant here: the fourteen files were not stale, they were **fabricated**.
`logging.md` documented a `tracing` ecosystem with **zero `tracing` call sites** in the tree (the
real facade is `log` + `env_logger` behind a custom `LogOrchestrator`/`LogPort`); `monitoring.md`
and `troubleshooting.md` documented a `/metrics` endpoint with no dependency and no route;
`output-formatting.md` documented two built-in formatters (`HtmlHerald`, `CodeHerald`) that exist
nowhere; `memory-management.md` fabricated the `GarrisonConfig`/`SqliteGarrison` builder API, a DB
migration schema, and a `VectorGarrison` type (the real subsystem is Sanctum); `production.md`
fabricated an OAuth2/three-role RBAC section over the real two-role bearer/`x-api-key` mechanism;
and both `production.md` and `cicd.md` recommended **Snyk**, the scanner this project measured and
removed on 2026-08-18. Presence and mtime settled nothing — every one of the fourteen carries an
evidence-bearing verdict row in `16-DOCS-01-VERDICTS.md` citing the command or `file:line` that
produced it. [ADR-0047](.planning/decisions/0047-architecture-appendix-disposition.md) settles
DOCS-02: the 311-line architecture appendix is **archive material**, says so in a banner, and
points at the live chapter; Sentinel — the one component of 19 missing from that chapter — was
given a home there rather than rebuilding a second competing architecture document. DOCS-03 holds
one `cargo doc` bar at **zero warnings** workspace-wide with all **76** D-05 entry points carrying
`# Examples`, and the 30 new examples are genuinely compile-and-run: **no `no_run`/`ignore`/`text`
fence was added by any plan**, verified by classifying every fence in every diff. Two items are
recorded open rather than closed quietly: FR-26.3's "79 entry points" is **not reproducible** from
the tree (11 + 35 + 30 = 76; the delta is isolated entirely to the `*Service` count and attributed
to a stale figure, with derivation commands recorded), and the Charm APT signing key behind DOCS-04's
`vhs` install **could not be corroborated against any source independent of `repo.charm.sh`** — the
project owner authorised the install accepting that gap, and both devcontainer Dockerfiles were
corrected after they initially claimed a "human-verified out-of-band" check that never happened.*

*Last updated: 2026-08-23 after **Phase 17: Additional LLM Provider Adapters** completed and
verified — 22 plans (11 planned, 11 added across three `/gsd-plan-phase 17 --gaps` runs), all four
requirements (PROV-01 … PROV-04) closed, `17-VERIFICATION.md` `passed` on its **fourth** pass at
16/16 must-haves. This was the **first phase beyond the ingest-derived roadmap** — not ingest
material, user direction of 2026-08-15. [ADR-0045](.planning/decisions/0045-additional-llm-provider-selection.md)
records the selection study with its criteria written down before any candidate was scored:
**build** — Kimi, Qwen, Grok, Ollama, Gemini; **reject, already covered by the generic
operator-configured OpenAI-compatible provider** — Groq, Together, Mistral, Fireworks, Bedrock;
**Meta/Llama** dispositioned by naming Ollama as the host it actually targets, since "Llama" names
a model family and not a provider. Every verdict was human-selected in an interactive
`/gsd-discuss-phase` session, none `--auto`-derived (D-00i). Six adapters ship: five named presets
over a shared `CompatEngine`, plus one generic `base_url`-configured provider. The engine's
`CompatRequestParameters` mechanism gates the five optional sampling parameters **per preset with
no vendor-name branching** — Grok declares `frequency_penalty`/`presence_penalty` absent because
xAI rejects them by presence, Kimi declares `temperature`/`top_p` absent because Moonshot enforces
fixed values. Gemini is not built on `CompatEngine` at all; `generateContent` is its own shape.
Two further ADRs: 0046 (facade LLM feature-flag wiring), and **0004 amended in place** — the
temperature-range gate in `PaladinBuilder::validate()` now fires only when the caller actually
expressed a temperature (`manual_temperature_override`), not unconditionally, and the ADR's text
was brought back into agreement with the shipped code rather than left to teach a stale contract.
CI at `76b859d`: 46 success, 3 skipped, 0 failures, re-queried first-hand by the verifier (which
corrected the orchestrator's own "44 success" count). The `Coverage` job runs
`cargo llvm-cov --fail-under-lines 82`, so its success **is** the ADR-0006 floor holding with all
nine adapters counted — the job emits no percentage, so the record carries the verdict and not a
number, and the earlier 85.01% figure is superseded rather than re-cited. The live four-vendor
smoke (8/8 probes on shipped defaults, no overrides) is **relayed evidence**, not verifier-executed:
no vendor credentials or egress exist in that sandbox. Two `WINDOWS.md` rows stay open by design —
id 14 (a compose healthcheck never validated by `docker compose config`) and id 19
(`.project/current-exports.txt` generated under default features only, carried forward as accepted
debt IN-01 by a recorded human decision in an interactive checkpoint, not an `--auto` inference).
Rows 15-18 are waived: the Snyk mandate was **removed** on 2026-08-18 after measurement — Snyk Code
found 0 of 4 planted vulnerabilities in Rust that it caught in equivalent JavaScript, and Snyk Open
Source has no Cargo support, so a "clean" result there meant nothing was analysed. The known gap it
leaves — **no static taint analysis for first-party Rust** — is stated plainly in
`.github/instructions/security.instructions.md` rather than papered over, with manual
credential-handling review as the standing control. The PROV-* bullets remain in Active pending the
v0.7.2 milestone close, per this project's convention of graduating requirements to Validated at
ship time.*

*Last updated: 2026-08-10 after **Phase 13: Milestone 9-12 Ground Truth & Recorded Account**
completed and verified — 13 plans across 4 waves, all five requirements (ORCH-01 … ORCH-05) closed
with cited evidence, UAT 1/1 passed, security `threats_open: 0`. This was the **last ground-truth
phase in the corpus**: `.planning/ledgers/milestone-09-12.md` is the fifth and final as-shipped
ledger, carrying all 120 Milestone 9-12 requirements as cited verdicts, and `REQUIREMENTS.md`'s
120-row draft is reduced to a pointer at it. Three ADRs: 0037 (the agent route surface is `/v1`,
correcting the one shipped mdbook page that named an unserved path), plus 0038 (`AgentProvisioner`
stays in `paladin-web`) and 0039 (Garrison and Arsenal absent from HTTP-served agents is a
**permanent** topology property, not planned scope) — both ratified at plan 13-09's blocking human
checkpoint rather than auto-resolved, with provenance recorded per D-00i. ADR-0029's version
trajectory is completed through `v0.6.0` and `PROMOTION.md` advanced to `0040`. Zero `.rs` files
were touched across all 13 plans — the phase's D-19 prohibition held and is independently
re-measured in the ledger's close-out amendment. Four forward hand-offs carry the residue to Phases
14, 15 and 16. One accepted residual risk (`AR-13-01` / threat T-13-20): `sidecar.md` embeds
`crates/doc-examples/src/sidecar.rs:34` via mdBook `{{#include}}`, and that example still posts to
the unprefixed `/agents/{id}/execute`; the original mitigation greped the markdown source, which
never contains the included literal, so the check ran in the wrong layer. Phase 14 owns the fix.
The ORCH-* bullets remain in Active pending the v0.7.2 milestone close, per this project's
convention of graduating requirements to Validated at ship time.*

*Last updated: 2026-08-09 after **Phase 11: Facade Residue & Deferred Register Disposition**
completed and verified — 5 plans, all four requirements (FACADE-01 … FACADE-04) satisfied, UAT
3/3 passed, security `threats_open: 0`. The phase wrote records, not code: D5's 17 `println!`
occurrences are recorded as deliberate rustdoc-example stdout rather than converted (the register
`.planning/registers/facade-01-rustdoc-stdout-disposition.md` corrects ROADMAP criterion 1 at
source); ADR-0034 replaces D1–D4's effort ratings with verbs, owners and triggers, withdrawing the
`user_service.rs` split to a three-owner split; ADR-0035 promotes the `paladin-ml` leaf-crate
placement condition out of DOC precedence without creating the crate; and the 20-row Milestone 9
candidate triage resolves to 14 done / 6 not a candidate / 0 still open, finding `paladin-arsenal`
and `paladin-sanctum` to be artefacts of a mis-written table rather than future crates. The
FACADE-* bullets remain in Active pending the v0.7.2 milestone close, per this project's
convention of graduating requirements to Validated at ship time.*

*Last updated: 2026-08-05 after **Phase 5: Milestone 2-3 Ground Truth** completed and verified —
13 plans across 10 waves, all six VERIFY requirements validated. `.planning/ledgers/milestone-02-03.md`
now carries all 118 run-2 requirements as cited verdicts: 64 satisfied (3 with caveat), 25 present
but unproven, 21 superseded by shipped code, 5 deferred with reason, and **3 genuinely outstanding**
— the inherited record was substantially more wrong about what was missing than about what was
broken. 141 unique cited paths, zero unresolved. Four ADRs settle the contested definitions: 0010
(epic numbering, corrected at source in `RELEASE_NOTES_MILESTONE_3.md`), 0011 (vision surfaces
coexist; the "absent" encryption requirement verified present-but-unwired), 0012 (live-API
missing-key behaviour), and 0006 amended in place — still the only coverage ADR. All three
previously-unverified blocks now carry written verdicts, reducing Phase 6's CLOSE-02 to three named
clusters: Epic 14 cluster 8.0, Epic 24 clusters 1.0 and 8.0. Epic 22 needs no work. Zero code files
were touched — the phase's own prohibition held across all 13 plans. Prior updates below.*

*Last updated: 2026-08-04 after **milestone v0.7.2 "Milestone 2-3 close-out" started** — Phases 5-6
scoped, 9 requirements (VERIFY-01 … VERIFY-06, CLOSE-01 … CLOSE-03). Phase 9's 2026-09-30 RustSec
acceptance deliberately deferred to a later milestone with ~8 weeks of margin. Prior updates below.*

*Last updated: 2026-08-04 after the **v0.7.1 "Milestone 1 close-out" milestone** shipped —
Phases 1-4, 38 plans, 88 tasks, 25/25 requirements verified. Nine ADRs (0001-0009) now hold every
contested definition; coverage measured at 85.92% against an 84% floor; all twelve manifests
converged on version 0.7.0 / edition 2024. Closed as `override_closeout` (one verification
override: Phase 1's timestamp, see MILESTONES.md). Audit status `tech_debt` — no unsatisfied
requirements, ten deferred items carrying named owners. Prior updates below.*

*Last updated: 2026-08-01 after **Phase 2: Functional Gap Closure** completed and verified
(GAP-01 … GAP-07 all closed; 11/11 plans). Prior update below.*

*Last updated: 2026-07-30 after **ingest run 5 of 5 — FINAL. THE INGEST IS COMPLETE.**
(`.project/Milestone_9-Classic-Orchestrator-Completion` +
`.project/Milestone_10-CI-Hardening-Release-Automation` +
`.project/Milestone_11-Documentation-Overhaul-Publish` + `.project/Milestone_12-Web-API` +
`.project/Deferred-QA-CICD-Completion` + `.project/project-management`, 46 docs; **cumulative 263
documents covered — 199 classified plus 64 task lists measured deterministically — 554
requirements, 86 forward requirements across 16 phases, 60 variant entries across 30 groups,
69 warnings, 0 locked decisions, 0 blockers, 11 ADR candidates**)*

---
*Last updated: 2026-09-08 after Phase 27 completion (v0.10.0 milestone; next: Phase 28
observability & tooling).*

---
*Last updated: 2026-09-09 after Phase 28 completion (v0.10.0 milestone; OBS-01…04 validated;
next: Phase 29 program gates & release — SHIP-01…04, the milestone's final phase).*

---
*Last updated: 2026-09-10 after Phase 29 completion (v0.10.0 milestone; SHIP-01…04 validated —
`MIGRATION.md` §9 complete with a CI "no TBD" gate, v0.9-config boot test and OpenAPI golden diff
proving backward compatibility, program acceptance audit `.project/v0.10.0/09-program-acceptance-audit.md`
passed with the D-16 tracing-overhead deviation accepted and reaffirmed at UAT, all thirteen manifests
at `0.10.0` with dated changelogs, 12/12 dry-run publish, WINDOWS.md `open_count: 0`, no tag cut.
**All 9 phases of v0.10.0 complete (137/137 plans)** — next: `/gsd-complete-milestone v0.10.0`.)*

*Last updated: 2026-09-14 after Phase 30 completion (v0.10.0 milestone extended with Token Economy
Phases 30-33; VOCAB-01…07 validated — ADR-0049 Commissary, ADR-0050 Treasurer reservation, ADR-0051 X-03
supersession, `commissary.md` page, `max_tokens` terminology table, Quartermaster purge; 10 of 13 phases,
140/140 plans; next: `/gsd-discuss-phase 31` Lossless Token Accounting).*

*Last updated: 2026-09-15 after Phase 31 completion (v0.10.0 milestone; ACCT-01…05 validated — lossless
`TokenUsage` carriers, streaming parity, herald/HTTP breakdown, migration register; 11 of 13 phases, 147/147 plans;
next: `/gsd-secure-phase 31` then `/gsd-discuss-phase 32` Unified Token Primitives).*

*Last updated: 2026-09-16 after Phase 32 completion (v0.10.0 milestone; PRIM-01…05 validated — one counting
contract on `TokenCounterPort::is_exact`, legacy counter pair removed, `paladin_llm::window` shared resolver, migration
register; 12 of 13 phases, 152/152 plans; next: `/gsd-secure-phase 32` then `/gsd-discuss-phase 33` Commissary In-Tree
Adoption).*

*Last updated: 2026-09-17 after Phase 33 verification (v0.10.0 milestone; COMM-01…04 validated — RAG rations
through `Commissary::dispense`, silent truncation retired, Phase 29 release gates re-sealed on `69500c9b`; UAT 23/23,
security `threats_open: 0`; 13 of 13 phases, 158/158 plans; next: push `feature/phase-33` for the CI coverage run,
then `/gsd-complete-milestone v0.10.0`).*

*Last updated: 2026-09-17 after Phase 35 completion (mdBook Currency: 60/60 `MB-nn` rows closed,
CURR-06…10 validated, 10/10 plans, verification 9/9; 15 of 17 phases, 177/177 plans; next:
`/gsd-discuss-phase 36` Rustdoc Zero-Warning Bar & Examples Currency, `/gsd-secure-phase 35` and
`/gsd-validate-phase 35` advisory).*

*Last updated: 2026-09-18 after Phase 36.1 completion (Deferred Items Closure: five registers, ledger rows 36-38 and two todos dispositioned, `open_count: 0`, CURR-16…21 validated, 14/14 plans, verification 6/6, CI run 35329107346 green; 17 of 18 phases, 204/204 plans; next: `/gsd-plan-phase 37` v0.10.0 Crate Release, `/gsd-secure-phase 36.1` and `/gsd-validate-phase 36.1` advisory).*

*Last updated: 2026-09-23 after Phase 37.1 completion (v0.10.1 Patch Release: `v0.10.1` tagged on merge commit `f7dae267`, release run `35659477719` green, 12/12 crates on crates.io at `0.10.1`, three `0.10.0` orphans yanked, `SHIP-06` validated and `SHIP-05` superseded; 16/16 plans, UAT 53/53, verification 6/6; 19 of 19 phases, 228/231 plans with 3 Phase 37 plans superseded; next: `/gsd-audit-milestone v0.10.0` then `/gsd-complete-milestone v0.10.0`, `/gsd-validate-phase 37` and `/gsd-validate-phase 37.1` advisory).*

---
*Last updated: 2026-09-23 after the **v0.10.0 "Durable Agent Execution Runtime" milestone close**
(Phases 22-37.1, 231 plans — 228 executed, 3 superseded — 574 tasks, 88/89 requirements with
SHIP-05 superseded by SHIP-06, 1,678 commits `495483ef..6a08c293`, 2026-09-01 → 2026-09-23).
Audit `tech_debt`, 0 gaps; all 19 phases `passed`. Closeout type `override_closeout` (0 unverified
phases; Phase 37's three superseded plans; two acknowledged open artifacts already deferred by
Phase 36.1). Released as `v0.10.0` (3/12 crates, orphans yanked) then `v0.10.1` (12/12 on
crates.io). Archived: `milestones/v0.10.0-ROADMAP.md`, `v0.10.0-REQUIREMENTS.md`,
`v0.10.0-MILESTONE-AUDIT.md`, `v0.10.0-phases/`. Tag `v0.10.0` already existed (cut 2026-09-18);
no new tag. This review: "What This Is" amended to the runtime it now is; v0.10.0 requirements
moved to Validated; Active emptied; Out of Scope audited with three settled positions added;
Context stamped; Key Decisions gained ADR-0042 … 0047 rows, outcomes for ADR-0049 … 0051 and the
carried phase-level decisions; Constraints updated for `paladin-eval` and MSRV 1.88. Next:
`/gsd-new-milestone` — new phases start at Phase 38.*

*Last updated: 2026-09-24 at the start of milestone v0.11.0 "Treasurer Spend Governance"
(`/gsd-new-milestone`): *Next Milestone Goals* replaced by *Current Milestone*; Active re-seeded;
new phases start at Phase 38.*

*Last updated: 2026-11-06 after Phase 58 "Crate Release" completed and `v0.11.1` shipped
(`/gsd-new-milestone`): *Next Milestone: not yet defined* replaced by *Current Milestone*; Active
re-seeded from `.project/v0.11.1/`; the four shape decisions (Responses API out, `${VAR}` refused at
boot, research skipped, smaller decisions per the outline) recorded; new phases start at Phase 52.*

*Last updated: 2026-12-02 at the start of milestone v0.12.0 "Hardening, Provider Completion and
Local Embeddings" (`/gsd-new-milestone`): *Next Milestone: not yet defined* replaced by *Current
Milestone*; Active re-seeded from the pending todos and PR #68; research selected; new phases start
at Phase 59.*

*Last updated: 2027-01-02 after Phase 70.1 "Pre-release gap closure" completed and verified
(89/89 must-haves, one by owner override; human UAT 8 of 8): HYG-10..15, DOCS-16..18 and CIREL-13
validated. Open defects were ruled on by the owner and the deferred ones carried to Phase 71 as
todos; WINDOWS rows 111-114 stay open and block `/gsd-ship`. Next: Phase 71 "Crate Release".*

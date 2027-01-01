---
schema_version: 1
open_count: 4
waived_count: 55
fixed_count: 60
total_count: 119
last_updated: 2027-01-01T18:44:00.772Z
---

# Broken Windows Ledger

> Cross-phase defect register. `/gsd-ship` blocks while `open_count > 0`.
> Waive with `gsd-tools windows waive <id> "<reason>"` (reason required).
> Mark fixed with `gsd-tools windows fixed <id>`.

| id | phase | kind | file | line | description | status | reason | recorded_at | resolved_at |
|----|-------|------|------|------|-------------|--------|--------|-------------|-------------|
| 1 | 01 | unmet-truth | .planning/ledgers/milestone-01.md |  | REQ-battalion-result-v1 (Epic 4 FR-4.2, cited in ADR-0002's Considered Options as 'superseded by the shipped superset') has no row anywhere in the Milestone 1 ledger's Epic 4 table, even though REQUIREMENTS.md's original ledger body carried it as 'Variant (group 4)'. Plan 01-08 Task 2's subset-check safety gate caught this and HALTED per the plan's explicit instruction rather than reducing REQUIREMENTS.md's Milestone 1 body to a pointer at an incomplete destination. | fixed |  | 2026-07-31T13:22:57.385Z | 2026-07-31T14:46:37.492Z |
| 2 | 03 | deviation | crates/paladin-storage/src/redis.rs |  | Live-server code paths of redis.rs (everything reaching through self.conn) remain uncovered by unit tests; deferred with reason, owner Phase 15 (PIPE), exerciser tests/integration/redis_queue_integration_test.rs (requires Docker) | waived | Predates the v0.9.0 tag (Phase 03, filed 2026-08-02) and shipped inside v0.9.0 as accepted debt per .planning/milestones/v0.9.0-MILESTONE-AUDIT.md (status: tech_debt, 0 critical blockers). What remains unproven: redis.rs's live-server code paths reaching through self.conn are still exercised only by tests/integration/redis_queue_integration_test.rs, which requires Docker and has never run in this devcontainer; owner remains Phase 15 (PIPE) per the row's own text. | 2026-08-02T15:41:28.892Z | 2026-09-10T01:58:05.756Z |
| 3 | 07 | deviation | .project/Milestone_5-Workspace-Decomposition/Epic_2/prd-paladin-ports-extraction.md |  | Task 3's requested single combined commit for ADR-0016 + PRD annotation was split into two atomic commits (9e8db80, 71ea46e) per standard task_commit_protocol; both files present, no content impact. | waived | Predates the v0.9.0 tag (Phase 07, filed 2026-08-06) and shipped inside v0.9.0 as accepted debt per .planning/milestones/v0.9.0-MILESTONE-AUDIT.md (status: tech_debt, 0 critical blockers). Nothing remains unproven: this is a process note (a requested single combined commit was split into two atomic commits, 9e8db80 and 71ea46e, per standard task_commit_protocol) with confirmed no content impact; the row was simply never triaged before v0.9.0 shipped. | 2026-08-06T18:09:04.871Z | 2026-09-10T01:58:05.936Z |
| 4 | 07 | deviation | .project/Milestone_5-Workspace-Decomposition/Epic_2/prd-paladin-ports-extraction.md |  | No fabricated 3rd strikethrough correction for CONTEXT.md D-08(5)'s anticipated section-1 Milestone 1/Epic 2 cross-reference — re-verified absent from live tree (matches ADR-0014's own flagged drift); acceptance criterion expecting >=3 strikethrough lines not met by design. | waived | Predates the v0.9.0 tag (Phase 07, filed 2026-08-06) and shipped inside v0.9.0 as accepted debt per .planning/milestones/v0.9.0-MILESTONE-AUDIT.md (status: tech_debt, 0 critical blockers). Nothing remains unproven: the anticipated third strikethrough correction was re-verified absent from the live tree at filing time (matching ADR-0014's own flagged drift) -- the row documents an acceptance criterion expecting >=3 strikethrough lines that was not met by design, not an outstanding defect. | 2026-08-06T18:09:08.207Z | 2026-09-10T01:58:06.102Z |
| 5 | 14 | unrun-verify | Cargo.toml |  | cargo test --workspace not run to completion for 14-01: system-wide disk exhaustion (830G/875G used, 0 avail on /workspace mount) blocked full workspace compile; targeted plan <verify> commands (paladin-ai lib config::agents, paladin-web full suite, paladin-server binary build, openapi drift guard, check-api-surface.sh) all passed | waived | Predates the v0.9.0 tag (Phase 14, filed 2026-08-12) and shipped inside v0.9.0 as accepted debt per .planning/milestones/v0.9.0-MILESTONE-AUDIT.md (status: tech_debt, 0 critical blockers). What remains unproven: a full cargo test --workspace for plan 14-01 was never re-run after the system-wide disk exhaustion (830G/875G used) that blocked it at filing time; only the plan's own targeted <verify> commands (paladin-ai lib config::agents, paladin-web full suite, paladin-server binary build, openapi drift guard, check-api-surface.sh) are confirmed passing. | 2026-08-12T16:51:08.832Z | 2026-09-10T01:58:06.265Z |
| 6 | 14 | unrun-verify | N/A (workspace-wide) |  | 14-04: full 'cargo test --workspace' not run — shared /workspace mount at 99%25 (13G free), matching 14-01's documented disk-exhaustion condition; the plan's own targeted verify (cargo test --bin paladin-server --features web-server, cargo fmt --check, cargo clippy --all-targets --features web-server -- -D warnings) all ran to completion and passed | waived | Predates the v0.9.0 tag (Phase 14, filed 2026-08-12) and shipped inside v0.9.0 as accepted debt per .planning/milestones/v0.9.0-MILESTONE-AUDIT.md (status: tech_debt, 0 critical blockers). What remains unproven: a full cargo test --workspace for plan 14-04 was never re-run after the shared /workspace mount's disk-pressure condition (13G free) that blocked it at filing time; only the plan's own targeted verify commands (paladin-server binary tests, cargo fmt --check, cargo clippy -D warnings) are confirmed passing. | 2026-08-12T17:13:58.989Z | 2026-09-10T01:58:06.436Z |
| 7 | 14 | deviation | CHANGELOG.md |  | 14-08's acceptance criterion expected >=2 'BREAKING' lines under the dated 0.8.0 section in root CHANGELOG.md; only 1 is present. 14-01 split the phase's two consumer-break BREAKING entries across root CHANGELOG.md (config-key rename) and crates/paladin-web/CHANGELOG.md (AgentAuthConfig field + OpenAPI scheme rename), one per file, per 14-01-SUMMARY.md's own D4 verification and this plan's own instruction to leave per-crate changelogs untouched. Both breaks are documented with a BREAKING entry and cite ADR-0040; only the single-file grep count in the plan's acceptance criteria was miscalibrated. | waived | Predates the v0.9.0 tag (Phase 14, filed 2026-08-12) and shipped inside v0.9.0 as accepted debt per .planning/milestones/v0.9.0-MILESTONE-AUDIT.md (status: tech_debt, 0 critical blockers). Nothing remains unproven: the acceptance criterion's >=2-BREAKING-lines-in-one-file expectation was miscalibrated -- 14-01-SUMMARY.md's own D4 verification confirms the phase's two consumer-break BREAKING entries were correctly split one per file across root CHANGELOG.md and crates/paladin-web/CHANGELOG.md, both citing ADR-0040. | 2026-08-12T18:05:57.086Z | 2026-09-10T01:58:06.593Z |
| 8 | 15.1 | unrun-verify | SECURITY-EXCEPTIONS.md |  | Plan 15.1-01 Task 2's inline verify python one-liner (block-split regex over the machine-readable register) fails with a pre-existing TOML parse error on the LAST exception block, because its lookahead doesn't stop before the trailing markdown code fence -- reproduced against the pre-edit file too, unrelated to this task's new row. Substituted an isolated per-block parse of just the new RUSTSEC-2026-0249 row (11/11 fields present) plus the real repo guard scripts/check-advisory-register.sh (exit 0) as equivalent proof. | waived | Predates the v0.9.0 tag (Phase 15.1, filed 2026-08-14) and shipped inside v0.9.0 as accepted debt per .planning/milestones/v0.9.0-MILESTONE-AUDIT.md (status: tech_debt, 0 critical blockers). What remains unproven: the inline verify python one-liner's pre-existing lookahead bug over SECURITY-EXCEPTIONS.md's trailing markdown fence was never fixed or re-run; the substituted isolated per-block parse of the new RUSTSEC-2026-0249 row plus scripts/check-advisory-register.sh (exit 0) stands as the equivalent proof on record, not a re-run of the original check. | 2026-08-14T00:49:21.261Z | 2026-09-10T01:58:06.758Z |
| 9 | 15.1 | unrun-verify | .github/workflows/ci.yml |  | Task 1 acceptance criterion 'git diff \| grep -c "^[+-].*cargo "' returns 4 not 0 -- matches step *name* text ('Cache cargo registry' etc.) removed by the migration, not actual cargo invocations. Verified via 'run: cargo' scoped grep returning 0 changed invocations. | waived | Predates the v0.9.0 tag (Phase 15.1, filed 2026-08-14) and shipped inside v0.9.0 as accepted debt per .planning/milestones/v0.9.0-MILESTONE-AUDIT.md (status: tech_debt, 0 critical blockers). Nothing remains unproven: the acceptance criterion's grep counted CI step *name* text ('Cache cargo registry' etc.) removed by the migration, not actual cargo invocations; the scoped 'run: cargo' grep returning 0 changed invocations was already performed and is the correct verification. | 2026-08-14T14:22:48.884Z | 2026-09-10T01:58:06.922Z |
| 10 | 15.1 | unrun-verify | .github/workflows/integration-tests.yml |  | Task 2's first automated verify literally asserts survivors=={pre-commit.yml} after migration, but integration-tests.yml (3 hand-rolled cache blocks) is still present -- deletion is plan 15.1-05's job, not yet executed in this wave, exactly per this plan's own Recorded discretion resolutions section. Substituted an assertion expecting survivors=={pre-commit.yml, integration-tests.yml}, both counts matching (1 and 3 respectively). | waived | Predates the v0.9.0 tag (Phase 15.1, filed 2026-08-14) and shipped inside v0.9.0 as accepted debt per .planning/milestones/v0.9.0-MILESTONE-AUDIT.md (status: tech_debt, 0 critical blockers). What remains unproven: integration-tests.yml's three hand-rolled cache blocks were still present at filing time by design (deletion deferred to plan 15.1-05); whether 15.1-05 actually removed them afterward was never re-checked against this row. | 2026-08-14T14:22:56.039Z | 2026-09-10T01:58:07.111Z |
| 11 | 15.1 | unrun-verify | .github/workflows/ci.yml |  | Task 2 acceptance criterion 'grep -rc restore-keys ci.yml feature-flags.yml release.yml' returns 0 for ci.yml -- returns 2, both from pre-existing prose comments in the examples job (added by plan 15.1-01, lines ~268/271) explaining why a restore-keys fallback alone is insufficient, not an actual YAML restore-keys: key. Verified via structural YAML walk: no step's with block contains a restore-keys key in any of the three files. | waived | Predates the v0.9.0 tag (Phase 15.1, filed 2026-08-14) and shipped inside v0.9.0 as accepted debt per .planning/milestones/v0.9.0-MILESTONE-AUDIT.md (status: tech_debt, 0 critical blockers). Nothing remains unproven: the 2 grep matches for restore-keys in ci.yml are pre-existing prose comments (lines ~268/271) explaining why a restore-keys fallback alone is insufficient, not actual YAML restore-keys keys; the structural YAML walk confirming no step's with-block contains the key was already performed. | 2026-08-14T14:23:03.057Z | 2026-09-10T01:58:07.279Z |
| 12 | 17 | unrun-verify | tests/integration/ollama_docker_test.rs |  | Ollama Docker-gated Tier 2 suite (17-07 Task 2) authored and proven to compile/clippy-clean/skip-gracefully, but never run against a real Ollama server -- no Docker daemon in the execution sandbox. Runtime behavior (generate/generate_stream/get_available_models/validate_model against real qwen2.5:0.5b) is unverified. | fixed | Resolved 2026-08-23 by a CI run on the pushed branch. The orchestrator queried the GitHub check-runs API directly for commit 76b859d (the SHA it pushed) rather than relying on a report: 44 checks success, 3 skipped, 0 failures. This is first-hand evidence at CURRENT HEAD, which is what these rows lacked -- the previously cited run was at ca211644 (2026-08-19), before ~2,160 lines of gap-closure code landed. The 'Ollama Integration Tests (live server)' job concluded success (completed 2026-08-23T16:55:44Z), exercising the Docker-gated Tier 2 suite this row recorded as unrun. | 2026-08-17T14:17:30.134Z | 2026-08-23T17:55:00.000Z |
| 13 | 17 | unrun-verify | Makefile |  | 17-07 Task 3: the workspace 82% line-coverage gate (make coverage) could not be run in this execution sandbox -- Redis (6380) and MinIO (9010) are unreachable because no Docker daemon is available, and the coverage target's own preflight fails fast on both. The coverage percentage with all six new adapters counted is UNMEASURED, not failing. cargo doc -p paladin-llm --no-deps (0 missing-docs warnings under the six new features) and a scoped clippy pass on touched targets were verified instead. | fixed | Resolved 2026-08-23 by a CI run on the pushed branch. The orchestrator queried the GitHub check-runs API directly for commit 76b859d (the SHA it pushed) rather than relying on a report: 44 checks success, 3 skipped, 0 failures. This is first-hand evidence at CURRENT HEAD, which is what these rows lacked -- the previously cited run was at ca211644 (2026-08-19), before ~2,160 lines of gap-closure code landed. The 'Coverage' job concluded success (completed 2026-08-23T16:59:08Z). That job runs `cargo llvm-cov --fail-under-lines 82`, so a success conclusion IS the >=82% workspace line-coverage assertion (ADR-0006) holding against the gap-closure code -- the exact measurement this row recorded as unrun. The job emitted no percentage into its check-run output, so the pass/fail verdict is recorded here rather than a figure. | 2026-08-17T14:17:37.112Z | 2026-08-23T17:55:00.000Z |
| 14 | 17 | deviation | docker/docker-compose.test.yml |  | 17-07 Task 2: ollama-test healthcheck uses 'ollama list' (native /api/tags) instead of the plan's preferred curl-based /v1/models check, because curl/wget availability in the ollama/ollama:0.3.14 base image could not be verified without Docker in this sandbox. 'ollama list' is a well-precedented dependency-free healthcheck for this exact image. Compose file syntax validated via python yaml.safe_load only -- 'docker compose config' itself was never run. | waived | Predates the v0.9.0 tag (Phase 17, filed 2026-08-17) and shipped inside v0.9.0 as accepted debt per .planning/milestones/v0.9.0-MILESTONE-AUDIT.md (status: tech_debt, 0 critical blockers). What remains unproven: the ollama-test healthcheck's use of 'ollama list' instead of a curl-based /v1/models check was never validated against a running Docker daemon in any authoring environment; 'docker compose config' itself was never run, only a python yaml.safe_load syntax check. | 2026-08-17T14:17:46.408Z | 2026-09-10T01:58:07.447Z |
| 15 | 17 | unrun-verify | crates/paladin-llm/src/gemini/adapter.rs |  | Snyk code scan (per snyk_rules.instructions.md) could not be run — no Snyk MCP tool or CLI available in this worktree's runtime (no network egress); recorded as not-run, never as passed | waived | Snyk mandate removed 2026-08-18: Snyk has no Rust coverage (SAST found 0 of 4 planted vulnerabilities that it caught in equivalent JavaScript; SCA has no Cargo support). The scan this row waits on cannot produce a meaningful result. Superseded by make security + clippy + manual credential review per .github/instructions/security.instructions.md. | 2026-08-17T19:33:52.477Z | 2026-08-19T13:55:48.872Z |
| 16 | 17 | unrun-verify | crates/paladin-llm/src/compat/engine.rs,crates/paladin-llm/src/kimi/adapter.rs,crates/paladin-llm/src/qwen/adapter.rs,crates/paladin-llm/src/grok/adapter.rs,crates/paladin-llm/src/ollama/adapter.rs,crates/paladin-llm/src/gemini/adapter.rs |  | Plan 17-10 verification step 7 (Snyk code scan over the five modified WR-04 adapter files plus compat/engine.rs) was not run — snyk_code_scan MCP tool unavailable in the executor runtime | waived | Snyk mandate removed 2026-08-18: Snyk has no Rust coverage (SAST found 0 of 4 planted vulnerabilities that it caught in equivalent JavaScript; SCA has no Cargo support). The scan this row waits on cannot produce a meaningful result. Superseded by make security + clippy + manual credential review per .github/instructions/security.instructions.md. | 2026-08-17T20:01:16.281Z | 2026-08-19T13:55:49.213Z |
| 17 | 17 | unrun-verify | crates/paladin-llm/src/gemini/adapter.rs |  | Plan 17-11's verification step 7 (Snyk code scan over crates/paladin-llm/src/gemini/adapter.rs) was not run -- no snyk_code_scan MCP tool and no Snyk CLI were available in the executor's runtime (no network egress). 17-11's own SUMMARY.md recorded this as not-run, never as passed. This row is the sibling of ids 15 and 16, filed 2026-08-18 by plan 17-17 after 17-VERIFICATION.md flagged 17-11's row as missing. | waived | Snyk mandate removed 2026-08-18: Snyk has no Rust coverage (SAST found 0 of 4 planted vulnerabilities that it caught in equivalent JavaScript; SCA has no Cargo support). The scan this row waits on cannot produce a meaningful result. Superseded by make security + clippy + manual credential review per .github/instructions/security.instructions.md. | 2026-08-18T02:10:42.462Z | 2026-08-19T13:55:49.665Z |
| 18 | 17 | unrun-verify | crates/paladin-llm/src/provider_factory.rs,tests/unit/llm/provider_factory_test.rs,crates/paladin-llm/src/openai_compatible/adapter.rs,crates/paladin-llm/src/gemini/adapter.rs,crates/paladin-llm/src/compat/engine.rs |  | Plans 17-12 through 17-16 each attempted the mandated Snyk code scan (per snyk_rules.instructions.md, imported into CLAUDE.md) over the files they modified; none could run -- no snyk_code_scan MCP tool and no Snyk CLI in this environment. All five SUMMARYs (17-12-SUMMARY.md, 17-13-SUMMARY.md, 17-14-SUMMARY.md, 17-15-SUMMARY.md, 17-16-SUMMARY.md) record their scans as not-run, never as passed. Filed 2026-08-18 by plan 17-17. | waived | Snyk mandate removed 2026-08-18: Snyk has no Rust coverage (SAST found 0 of 4 planted vulnerabilities that it caught in equivalent JavaScript; SCA has no Cargo support). The scan this row waits on cannot produce a meaningful result. Superseded by make security + clippy + manual credential review per .github/instructions/security.instructions.md. | 2026-08-18T02:10:55.983Z | 2026-08-19T13:55:50.375Z |
| 19 | 17 | deviation | .project/current-exports.txt |  | The public-API surface snapshot .project/current-exports.txt was regenerated under default features only, so KimiAdapter, QwenAdapter, GrokAdapter, OllamaAdapter, GeminiAdapter and OpenAiCompatibleAdapter do not appear in it and cannot be checked for public-API drift. This is consistent with D-11's unchanged default feature set and is not itself wrong. 17-REVIEW.md records it as IN-01, non-blocking, with the suggested follow-up of generating an --features llm-all variant or documenting its absence. It was excluded from the 2026-08-18 gap-closure scope by explicit developer decision, taken in an interactive AskUserQuestion checkpoint in the orchestrating /gsd-plan-phase 17 --gaps session -- a recorded human choice, not an --auto inference -- and is therefore carried forward as accepted debt (IN-01) rather than dropped. Filed 2026-08-18 by plan 17-17. | waived | Predates the v0.9.0 tag (Phase 17, filed 2026-08-18) and shipped inside v0.9.0 as accepted debt per .planning/milestones/v0.9.0-MILESTONE-AUDIT.md (status: tech_debt, 0 critical blockers). What remains unproven: the public-API surface snapshot .project/current-exports.txt still excludes KimiAdapter/QwenAdapter/GrokAdapter/OllamaAdapter/GeminiAdapter/OpenAiCompatibleAdapter (default-features-only regeneration); 17-REVIEW.md recorded this as IN-01, non-blocking, deliberately excluded from the 2026-08-18 gap-closure scope by an explicit interactive human decision -- carried forward as accepted debt, not re-measured here. | 2026-08-18T02:11:05.490Z | 2026-09-10T01:58:07.612Z |
| 20 | 17 | deviation | crates/paladin-llm/src/gemini/adapter.rs |  | Live vendor smoke run for plan 17-18 (2026-08-22) found Gemini's generate() probe FAILS on GEMINI_DEFAULT_MODEL=gemini-2.5-flash: vendor error 'This model models/gemini-2.5-flash is no longer available to new users. Please update your code to use models/gemini-3.6-flash'. Model-list probe still PASSES (model present in live catalog), so this is a vendor-side default-model deprecation, not a regression from 17-18's CompatRequestParameters change -- Gemini is not built on CompatEngine at all and is structurally unaffected by it. Confirmed identical before and after this plan's code changes. Out of scope for 17-18 (gemini/adapter.rs not in files_modified); candidate follow-up: refresh GEMINI_DEFAULT_MODEL similarly to this plan's Grok refresh. | fixed | Fixed by the orchestrator between waves 1 and 2 of /gsd-execute-phase 17 --gaps-only (commit 954b750). GEMINI_DEFAULT_MODEL -> gemini-3.6-flash and GEMINI_FALLBACK_MODELS -> [gemini-3.6-flash, gemini-3.5-flash], every entry verified by a live generateContent call on 2026-08-22 rather than taken from the vendor deprecation message on faith. No pro-family fallback entry: gemini-2.5-pro and gemini-3-pro-preview are retired, gemini-3.6-pro is absent from v1beta, and gemini-pro-latest / gemini-3.1-pro-preview returned quota errors on the available credential -- an unverified identifier is what this refresh exists to remove. Escalated out of follow-up status because plans 17-19, 17-21 and 17-22 each carry a must_have requiring Gemini to PASS both live probes, and 17-22 requires four vendors PASS; leaving it open would have made three downstream must_haves unachievable. Live harness after the fix: Grok PASS/PASS, Gemini PASS/PASS. | 2026-08-22T16:29:02.316Z | 2026-08-22T16:52:00.000Z |
| 21 | 17 | unrun-verify | crates/paladin-llm/src/qwen/adapter.rs |  | Plan 17-21 Task 2 is BLOCKED on an Alibaba Cloud Model Studio account entitlement, not on any code defect. After Task 1 moved QWEN_DEFAULT_BASE_URL to the US (Virginia) compatible-mode endpoint, the credential authenticates there correctly -- GET /models returns 92 entries with qwen-plus present, versus invalid_api_key at the previous dashscope-intl (Singapore) default, which is the measurement that proves the reversal right. But every chat-completion invocation returns HTTP 403 {"code":"Model.AccessDenied"}. The plan's executor ruled out a stale-identifier explanation across 78 qwen-prefixed identifiers and their -us regional variants, two unrelated model families hosted on the same workspace (deepseek-v4-flash, glm-5.1), and both the OpenAI-compatible and native DashScope invocation endpoints; the orchestrator independently reproduced the same 403 on qwen-plus. Consequence: the Qwen generate() probe cannot PASS, so plan 17-21's remaining must_haves (QWEN_FALLBACK_MODELS refreshed from a live-measured catalog, the five sampling-parameter verdicts, both temperature_range endpoints) are unmeasurable, and plan 17-22's 'four vendors PASS' clause is unachievable. Note that 17-21-SUMMARY.md exists with frontmatter status: blocked, but phase-plan-index keys off file EXISTENCE, so 17-21 reads as complete to the index and will be skipped by a plain --gaps-only re-run. It is deliberately NOT marked complete in ROADMAP.md. Required human action: in the Model Studio console, for the workspace tied to DASHSCOPE_API_KEY, select US (Virginia) and activate model invocation for at least qwen-plus, clearing whatever billing/quota/terms gate the console surfaces -- the API returns only the generic Model.AccessDenied code. Verify with: cargo run -p paladin-llm --example live_vendor_smoke --features kimi,qwen,grok,gemini (DASHSCOPE_BASE_URL left unset); Qwen's generate line should read PASS. Filed 2026-08-22 by the /gsd-execute-phase 17 --gaps-only orchestrator; the developer chose to continue waves 4 and 5 with Qwen recorded as catalog-verified / invocation-blocked rather than wait. | fixed | Resolved 2026-08-23, externally: the operator's DASHSCOPE_API_KEY was replaced with a Singapore-scoped credential (the entitlement-blocked key was Virginia-scoped and workspace-specific). Against the new key and the corrected shipped default (dashscope-intl, Singapore -- plan 17-21 gap closure), every measured request succeeded: GET /models returned 162 entries, generate() returned real completions for qwen-plus and candidate qwen3.7-plus, and all five optional sampling parameters plus both temperature_range endpoints were probed individually with no rejection below DashScope's documented [0.0, 2.0) temperature ceiling. No code change resolved this row -- it was never a code defect -- but the previously-blocked live_vendor_smoke run now exits 0 with all four vendors (Kimi, Qwen, Grok, Gemini) PASSING both probes and no DASHSCOPE_BASE_URL override, closing plan 17-22's 'four vendors PASS' clause. See 17-21-SUMMARY.md's 2026-08-23 update for the full measurement record. [Ledger normalization 2026-08-23: this row was originally written with kind "blocker" and status "resolved", neither of which is in the WINDOWS.md schema vocabulary (kinds: stub\|todo\|fixme\|skipped-test\|lint-warning\|unmet-truth\|unrun-verify\|deviation; statuses: open\|waived\|fixed). The off-schema values made the whole ledger unreadable to gsd-tools. Reclassified to kind=unrun-verify (a live-vendor verification that could not be executed) and status=fixed; the substance of the record is unchanged.] | 2026-08-22T18:05:00.000Z | 2026-08-23T12:55:15.198Z |
| 22 | 22 | unrun-verify | crates/paladin-storage/src/waypoint/postgres.rs |  | Postgres Tier 2 contract-suite pass against a real postgres-test service is unverified (no Docker in the execution environment); compile, lint, and the clean-skip path are proven. Run make test-integration-docker to close. | fixed |  | 2026-09-02T00:00:49.385Z | 2026-09-10T01:59:40.184Z |
| 23 | 22 | deviation | crates/paladin-battalion/src/engine/bridges.rs |  | from_campaign extends the ENG-FR-19 default three-field schema with one dedicated LastWrite field per Paladin (not literally exactly three fields for this constructor) so a general DAG's concurrent fan-out siblings never hit a DispatchConflict; from_formation/from_phalanx remain exactly three fields as specified | waived | Design deviation recorded and reasoned in 22-11-SUMMARY.md (WarGraph::from_formation/from_phalanx/from_campaign bridge constructors, Phase 22): from_campaign extends the ENG-FR-19 default three-field schema with one dedicated LastWrite field per Paladin because a single shared output field under LastWrite would hard-conflict the instant two Campaign fan-out siblings execute in the same superstep -- a structural certainty for the general-DAG case this bridge supports. from_formation and from_phalanx remain literally exactly three fields, matching ENG-FR-19 precisely; every other must-have truth and acceptance criterion (byte-for-byte golden equivalence, legacy services untouched, NodeId/fingerprint determinism, empty-list handling) is met exactly as written, including the specific 'exactly three fields' test proven against from_formation's own schema. Not an unmet FR per 29-04-SUMMARY.md/29-07-SUMMARY.md, which raise no finding against this row. | 2026-09-02T03:29:38.826Z | 2026-09-10T01:58:40.149Z |
| 24 | 22 | deviation | tests/integration/e2e_crash_resume_test.rs | 112 | loop_gate self-loop node made a graph entry to sidestep the Frontier::is_ready self-loop join-deadlock property, rather than fixed structurally; flagged for plan 22-16's fixture audit (acceptance 2a) | waived | Design deviation recorded and audited in 22-16-SUMMARY.md (the per-fixture strandedness/readiness audit this row's own description names as owner): loop_gate's graph-entry arrangement in tests/integration/e2e_crash_resume_test.rs is classified 'readiness dodge', not strandedness -- Frontier::is_ready leaves a self-loop's own edge Pending until the node has run once, so a non-entry arrangement would deadlock the fixture permanently. The arrangement is kept by design; the module doc comment was corrected in 22-16 to name Frontier::is_ready as the real cause rather than removing anything. Cross-referenced by name in 29-04-SUMMARY.md's audit Section 4 as an already-open, already-scoped row -- not raised as an unmet FR by either 29-04-SUMMARY.md or 29-07-SUMMARY.md. | 2026-09-02T18:04:03.616Z | 2026-09-10T01:58:40.314Z |
| 25 | 22 | deviation | crates/paladin-battalion/src/engine/superstep.rs | 1220 | self_loop_graph test helper makes its looping node a graph entry to sidestep the Frontier::is_ready self-loop join-deadlock property (same root cause as e2e_crash_resume_test.rs); flagged for plan 22-16's fixture audit (acceptance 2a) | waived | Design deviation recorded and audited in 22-16-SUMMARY.md, same root cause and disposition as WINDOWS.md row 24: the self_loop_graph test helper in crates/paladin-battalion/src/engine/superstep.rs is classified 'readiness dodge' (Frontier::is_ready's Pending-self-edge behavior), kept by design since removing the graph-entry arrangement would deadlock all three tests it backs (self_loop_runs_exactly_three_times_when_approved_on_third_visit, self_loop_never_approved_trips_node_visit_limit_at_five, self_loop_at_four_visits_does_not_trip). Cross-referenced by name in 29-04-SUMMARY.md's audit Section 4 -- not raised as an unmet FR by either 29-04-SUMMARY.md or 29-07-SUMMARY.md. | 2026-09-02T18:04:11.984Z | 2026-09-10T01:58:40.477Z |
| 26 | 24 | unrun-verify | crates/paladin-storage/src/waypoint/contract_tests.rs |  | Phase 24's new Postgres Tier-2 contract-suite cases (awaiting_input_payload_round_trips, fork_of_round_trips, latest_prefers_most_recently_created_across_branches, D-02/D-14/D-15) self-skip locally (no Docker in this devcontainer) and are provable only via CI's postgres-integration job; never recorded as passed locally (D-28). | fixed |  | 2026-09-05T08:06:14.731Z | 2026-09-10T01:59:42.547Z |
| 27 | 24 | unrun-verify | Makefile |  | Phase 24's gate-evidence coverage measurement used cargo llvm-cov --workspace --features web-server (87.11% line coverage, above the 82% ADR-0006 floor) rather than the canonical make coverage/scripts/coverage.sh invocation (--features integration-tests,llm-all), because Redis and MinIO are unreachable -- no Docker daemon in this devcontainer, matching the Phase 17 precedent (row 13). Not recorded as CI's official figure. | fixed |  | 2026-09-05T08:06:30.095Z | 2026-09-10T01:59:45.569Z |
| 28 | 25 | unrun-verify | crates/paladin-storage/src/node_cache/redis.rs |  | RedisNodeCache Tier-2 live-server contract suite (redis_node_cache_runs_the_full_contract_suite, redis_keys_are_namespaced_by_the_configured_prefix, redis_ttl_is_set_on_the_server_not_only_in_the_payload) never executed against a real Redis server in any authoring environment -- Docker/Redis absent from devcontainer; evidence is CI-only via the new redis-cache-integration job | fixed |  | 2026-09-05T21:18:05.117Z | 2026-09-10T01:59:44.038Z |
| 29 | 27 | deviation | crates/paladin-web/src/assistant_controller.rs | 396 | GET /assistants merges synthetic code-registry entries only on the first page (cursor=None); a heterogeneous keyset merge across the stored repository and the in-process AgentRegistry across multiple pages is out of scope for 27-12 (documented in-code). | waived | Design deviation documented in-code (crates/paladin-web/src/assistant_controller.rs:396) and recorded in 27-12-SUMMARY.md (Phase 27): merging synthetic code-registry entries into GET /assistants only on the first page (cursor=None) is 27-12's own stated scope boundary -- a heterogeneous keyset merge across the stored repository and the in-process AgentRegistry spanning multiple pages was explicitly out of scope. Not raised as an unmet FR by 29-04-SUMMARY.md or 29-07-SUMMARY.md. | 2026-09-08T07:12:32.829Z | 2026-09-10T01:58:40.653Z |
| 30 | 27 | deviation | scripts/sdk-smoke/smoke.ts |  | TypeScript generated-client field/method names (Configuration/AssistantsApi/RunsApi) could not be verified against the real openapi-generator-cli output locally (no Java, no Docker in this devcontainer) -- CI's own sdk-clients job is the first real proof; if the generated shape differs, the fix is localized to smoke.py/smoke.ts's field access. | waived | Design deviation recorded in 27-18-SUMMARY.md (Phase 27, which created scripts/sdk-smoke/smoke.ts and the sdk-clients CI job) and reaffirmed in 27-21-SUMMARY.md's own key-decisions note: the generated TypeScript client's field/method names (Configuration/AssistantsApi/RunsApi) cannot be verified locally against real openapi-generator-cli output (no Java, no Docker in this devcontainer); 27-21-SUMMARY.md explicitly declined to commit a local ambient-module stub for exactly this reason, since it could silently diverge from CI's real generator output. CI's sdk-clients job is the first and only real proof and 27-CI-EVIDENCE.md records it PASS (job 102125436564, run 34245093476). Not raised as an unmet FR by 29-04-SUMMARY.md or 29-07-SUMMARY.md. | 2026-09-08T11:32:15.185Z | 2026-09-10T01:58:40.818Z |
| 31 | 27 | deviation | src/application/services/run/worker.rs |  | (WR-02) A run against a code-registered Runnable::Agent assistant is excluded from both the D-24 live event bus and the PLAT-FR-14 webhook delivery hook -- run_agent's two return paths write status/outcome and ack/nack directly, never reaching event_bus.bind/publish or webhook_deliveries.enqueue. Documented on the event_bus/webhook_deliveries field docs and on run_agent itself (worker.rs), mirrored in webhook/mod.rs's WebhookPayload docs and in docs/src/api-reference/platform-api.md's Webhooks Known limitations subsection, and pinned by agent_kind_run_with_a_webhook_enqueues_no_delivery (worker_tests.rs). Closing condition: wire both hooks into run_agent's two return paths (success and record_engine_failure) and invert the pinning test so it asserts a delivery IS enqueued. | waived | (WR-02) Design deviation documented in-code and recorded in 27-23-SUMMARY.md (Phase 27): a run against a code-registered Runnable::Agent assistant is excluded from both the D-24 live event bus and the PLAT-FR-14 webhook delivery hook by run_agent's two direct-write return paths in src/application/services/run/worker.rs. Documented on the event_bus/webhook_deliveries field docs, on run_agent itself, in webhook/mod.rs's WebhookPayload docs, in docs/src/api-reference/platform-api.md's Webhooks Known limitations subsection, and pinned by agent_kind_run_with_a_webhook_enqueues_no_delivery (worker_tests.rs). Closing condition (wiring both hooks into run_agent's two return paths) remains open follow-up work, not an unmet FR per 29-04-SUMMARY.md/29-07-SUMMARY.md, which raise no finding against this row. | 2026-09-08T13:48:16.000Z | 2026-09-10T01:58:40.992Z |
| 32 | 27 | deviation | crates/paladin-web/src/run_controller.rs |  | (WR-03) The three run read routes (GET /runs, GET /runs/{run_id}, GET /runs/{run_id}/webhook-deliveries) require authentication only -- RunQuery carries no caller identity and neither RunRepositoryPort::list/get nor WebhookDeliveryRepositoryPort::list_for_run applies a requester-derived filter, so any authenticated principal of any role can read every run in the deployment, including another caller's webhook target URL (secret redacted, URL not) and run_id enumeration is easier than for a random identifier since run_id is a time-ordered UUIDv7. Documented in run_controller.rs's module docs (Read scope section) and in docs/src/api-reference/platform-api.md's Authentication and scopes section. Accepted for v0.10 as a single-tenant/mutually-trusted-principal deployment model (T-27-23-02). Closing condition: a per-caller/tenant filter on RunQuery/get/list_for_run across the controller and the repository adapters. | waived | (WR-03) Design deviation documented in-code and recorded in 27-23-SUMMARY.md (Phase 27, threat T-27-23-02): the three run read routes (GET /runs, GET /runs/{run_id}, GET /runs/{run_id}/webhook-deliveries) in crates/paladin-web/src/run_controller.rs require authentication only, with no per-caller/tenant filter on RunQuery/list/get, accepted for v0.10 as a single-tenant/mutually-trusted-principal deployment model. Documented in run_controller.rs's module docs (Read scope section) and docs/src/api-reference/platform-api.md's Authentication and scopes section. Closing condition (a per-caller/tenant filter across the controller and repository adapters) remains open follow-up work, not an unmet FR per 29-04-SUMMARY.md/29-07-SUMMARY.md. | 2026-09-08T13:48:16.000Z | 2026-09-10T01:58:41.161Z |
| 33 | 28 | deviation | src/application/services/run/events.rs |  | map_trace_event's ParleyRaised->parley and RunFinished->done/error payloads keep the top-level waypoint_id/parleys/status/message field NAMES but carry null/reduced content (no prompt/choices/expires_at, no cancelled-vs-halted distinction) since TraceEvent::ParleyRaised/RunFinished do not carry that data by design (D-05); full detail still reachable via GET /threads/{id}/state. | waived | Design deviation recorded and documented in 28-11-SUMMARY.md (Phase 28), by design per 28-CONTEXT.md D-05 (payloads are bounded by construction; values are opt-in, redacted, then capped): TraceEvent::ParleyRaised/RunFinished do not carry prompt/choices/expires_at or a cancelled-vs-halted distinction, so map_trace_event's parley/done/error payloads in src/application/services/run/events.rs keep the top-level field names but carry null/reduced content. Full detail remains reachable via GET /threads/{id}/state. Not raised as an unmet FR by 29-04-SUMMARY.md or 29-07-SUMMARY.md. | 2026-09-09T03:42:33.069Z | 2026-09-10T01:58:41.330Z |
| 34 | 28 | stub | src/application/cli/commands/run.rs | 268 | run_run_export: Waypoints-source + no-real-graph resolution derives no fired edges (visits only) -- empty placeholder GraphShape passed to from_waypoints when no real graph is resolved yet | waived | Design deviation/stub recorded in 28-13-SUMMARY.md (Phase 28): run_run_export's Waypoints-source path in src/application/cli/commands/run.rs:268 derives no fired edges (visits only) when no real graph is resolved yet, passing an empty placeholder GraphShape to from_waypoints. Recorded as a known, scoped limitation in that plan's own documentation, not a silently-shipped gap. Not raised as an unmet FR by 29-04-SUMMARY.md or 29-07-SUMMARY.md. | 2026-09-09T04:57:28.596Z | 2026-09-10T01:58:41.503Z |
| 35 | 28 | deviation | .planning/phases/28-observability-tooling/28-BENCH-EVIDENCE.md |  | PRD 07 acceptance 6's <=3% superstep-overhead bar with tracing on was measured and FAILED: log_sink +22.18%, composite +18.46%, against a ~110us untraced baseline (28-BENCH-EVIDENCE.md). Both genuinely fail the bar. ACCEPTED for v0.10.0 as a documented deviation (D-16) because tracing sinks are opt-in (no sink -> no overhead), trace.state_values defaults off, and the microbenchmark is all-Function-node with no LLM latency to amortise the overhead against -- so no v0.9 workflow and no default v0.10 workflow pays it. Maintainer sign-off recorded at Phase 28 close-out UAT (2026-09-09, STATE.md D-37). Follow-up: re-scope the bar to an I/O-bound superstep. Same record lives in the program acceptance audit (.project/v0.10.0/09-program-acceptance-audit.md, Accepted deviation for v0.10.0 subsection), docs/src/operations/observability.md's Known limitations bullet, and the root CHANGELOG.md's [0.10.0] Known limitations entry (plan 29-09). | waived | ACCEPTED for v0.10.0 per 29-CONTEXT.md D-16 and STATE.md's Phase 28 close entry D-37: the maintainer signed off on this measured FAIL at Phase 28 close-out UAT (2026-09-09) rather than requiring a pre-release fix, because tracing sinks are opt-in, trace.state_values defaults off, and the microbenchmark is all-Function-node with no LLM latency to amortise the overhead against. Recorded (not re-litigated) in the program acceptance audit's Accepted deviation for v0.10.0 subsection per 29-07-SUMMARY.md. Follow-up (re-scoping the bar to an I/O-bound superstep) remains open engineering work, tracked in 29-CONTEXT.md's Deferred Ideas, not a reason to block this release. | 2026-09-10T01:59:53.866Z | 2026-09-10T02:00:11.423Z |
| 36 | 31 | unmet-truth | docs/src (workspace-wide) |  | cargo doc --workspace --no-deps emits 16 pre-existing warnings (private intra-doc links, unclosed HTML tags) unrelated to ACCT-04/token accounting; see deferred-items.md Plan 31-05 entry | fixed |  | 2026-09-15T06:23:45.171Z | 2026-09-17T23:54:41.289Z |
| 37 | 32 | deviation | crates/paladin-memory/src/token_counter/mod.rs | 3 | Pre-existing broken intra-doc link [HeuristicTokenCounter] blocks cargo doc -p paladin-memory --features content-processing --no-deps under -D warnings; confirmed present on pre-task base commit, unrelated to plan 32-03's removal (logged in deferred-items.md) | fixed |  | 2026-09-15T16:43:27.667Z | 2026-09-17T23:54:41.450Z |
| 38 | 36 | deviation | src/application/services/paladin/paladin_execution_service.rs | 1648 | ToolErrorMode::FailRun builds PaladinError::ArmamentFailed.reason from raw e.to_string(), bypassing ToolResultFormatter's redact-then-bound sanitizer -- contradicts the variant's own doc comment (paladin_error.rs) promising a redacted summary; discovered by examples/agent_runtime_middleware.rs (36-08), not fixed (D-18 docs-only phase boundary) | fixed |  | 2026-09-17T22:05:24.451Z | 2026-09-18T05:30:55.607Z |
| 39 | 31 | deviation | tests/cli_isolation_test.rs | 158 | TEST DRY RUN DO NOT COMMIT | waived | Executor error during plan 36.1-13: this row was minted accidentally while probing the gsd-tools windows append CLI's required-flag syntax before any mutation was intended (the tool has no dry-run mode). It is not a register defect. Owner: n/a. Re-check: none required — see 36.1-13-SUMMARY.md Deviations for the full account; the real cli_isolation register-entry row was minted separately immediately after this one. | 2026-09-18T05:29:45.344Z | 2026-09-18T05:30:06.030Z |
| 40 | 31 | deviation |  |  | The cli_isolation register entry (also appears in the Phase 32 register): test_cli_feature_is_not_default panicked whenever the cli feature was forced on by a whole-workspace feature union. Fixed by rewriting the guard to assert Cargo.toml's declared [features] default array instead of the build's own cfg. Closed by 45dd7603 (36.1-01). | fixed |  | 2026-09-18T05:30:49.001Z | 2026-09-18T05:30:49.224Z |
| 41 | 34 | todo | .planning/todos/pending/2026-08-13-verify-local-coverage-reproduction.md |  | The container-machine coverage walk (Phase 34 register, plan 34-04 Task 2 folded todo): verify local make coverage reproduces CI's 82.39% figure via make services-up + make coverage. This devcontainer has no Docker (which docker empty); dispositioned in .planning/todos/pending/2026-08-13-verify-local-coverage-reproduction.md by 01640b59 (36.1-12), comparison target re-pointed at the Phase 37 pre-merge CI coverage run. | waived | Owner: repo maintainer. Re-check: 2026-10-16. | 2026-09-18T05:30:49.395Z | 2026-09-18T05:30:49.641Z |
| 42 | 34 | deviation | scripts/check-public-api-examples.sh |  | The public-API examples script's scope drift (Phase 34 register, plan 34-07 Task 2): scripts/check-public-api-examples.sh drifted from 76 to 101 entry points, 19 MISSING items, gate unwired from make/pre-commit/CI. Wired, refrozen at 101 and all 19 fixed across plans 36.1-05 through 36.1-11. Closed by b86a706b (36.1-11). | fixed |  | 2026-09-18T05:30:49.861Z | 2026-09-18T05:30:50.111Z |
| 43 | 34 | unmet-truth | .github/workflows/ci.yml | 546 | The CI examples-count comment (Phase 34 register, plan 34-08 Task 1): ci.yml:546 was recorded as stale (47 .rs files / 4 declared [[example]] targets). Verified 2026-09-18: the comment already reads 62 .rs files / 8 declared targets, matching find examples -name '*.rs' \| wc -l = 62 and grep -c '^[[example]]' Cargo.toml = 8 -- Phase 36 fixed this in passing (closed-by-drift). No edit made in this phase (D-14). Closed by 09bc7d96 (Phase 36, verified in 36.1-13). | fixed |  | 2026-09-18T05:30:50.293Z | 2026-09-18T05:30:50.520Z |
| 44 | 34 | unmet-truth | .planning/PROJECT.md | 28 | The corpus claim about crate-level example directories (Phase 34 register, plan 34-09 Task 2 item 1): PROJECT.md said 47 .rs files under examples/, 4 declared [[example]] targets, no crate under crates/ ships its own examples/ directory -- all three stale (now 62 / 8 / paladin-llm ships examples/live_vendor_smoke.rs). Corrected in place at both occurrences. Closed by 45454138 (36.1-12). | fixed |  | 2026-09-18T05:30:50.689Z | 2026-09-18T05:30:50.911Z |
| 45 | 34 | todo | .planning/todos/pending/2026-09-13-evaluate-rustfs-replacement-for-minio.md |  | The object-store adapter evaluation (Phase 34 register, plan 34-09 Task 2 item 2 folded todo): evaluate replacing MinIO with RustFS in the dev/test stack. Adapter build with parity tests, past v0.10.0 by its own text. Dispositioned in .planning/todos/pending/2026-09-13-evaluate-rustfs-replacement-for-minio.md by 01640b59 and named as a v2 candidate (FUT-10) by dcdc6138 (36.1-12). | waived | Owner: repo maintainer. Re-check: 2026-10-16. | 2026-09-18T05:30:51.095Z | 2026-09-18T05:30:51.325Z |
| 46 | 35 | unmet-truth | docs/src/contributing/contributing-providers.md | 272 | The provider guide's adapter import path (Phase 35 register, plan 35-01 Task 3 item 1): contributing-providers.md lines 272 and 367 used the pre-decomposition facade module path (paladin::infrastructure::adapters::llm::myprovider_adapter). Corrected to the live per-crate layout (paladin_llm::myprovider::MyProviderAdapter) and the Step 5 pub mod declaration matched to Step 1's module name. Closed by c0661030 and 51f25050 (36.1-03). | fixed |  | 2026-09-18T05:30:51.492Z | 2026-09-18T05:30:51.711Z |
| 47 | 35 | unmet-truth | docs/src/contributing/testing-guide.md | 96 | The testing guide's fixture-path claim (Phase 35 register, plan 35-06): testing-guide.md's tests/ ASCII tree at line 96 and elsewhere showed fabricated file names and placed config.test.yml under fixtures/ (it lives at the repository root). Whole tree rebuilt from ls -p tests truth. Closed by 685bab79 (36.1-04). | fixed |  | 2026-09-18T05:30:51.887Z | 2026-09-18T05:30:52.113Z |
| 48 | 35 | unmet-truth | docs/src/appendix/cli-configuration.md | 409 | The CLI appendix's two troubleshooting entries (Phase 35 register, plan 35-07): cli-configuration.md:409 (Garrison) and :422 (Arsenal) told a reader to verify a TODO marker at a source line that no longer exists in src/application/cli/commands/agent.rs. Rewritten to name the live config key and loader wiring the agent command performs, mirroring the page's own Scheduler entry. Closed by a807c025 (36.1-03). | fixed |  | 2026-09-18T05:30:52.298Z | 2026-09-18T05:30:52.520Z |
| 49 | 35 | unmet-truth | docs/src/appendix/battalion-patterns-guide.md | 43 | The adapter type casing across the book (Phase 35 register, plan 35-09): OpenAiAdapter appeared mis-cased at eleven word-boundary sites across seven docs/src pages against the shipped OpenAIAdapter casing (crates/paladin-llm/src/openai/adapter.rs:280). One casing-only sweep commit corrected all eleven sites; grep -rnw OpenAiAdapter docs/src now empty. Closed by a1bd0ca5 (36.1-04). | fixed |  | 2026-09-18T05:30:52.701Z | 2026-09-18T05:30:52.930Z |
| 50 | 35 | unmet-truth | docs/src/deployment/cicd.md | 280 | The deployment page's uncaptioned YAML (Phase 35 register, security audit of 2026-09-17): cicd.md's Deploy to Kubernetes block (line 280) and eight Best Practices YAML fragments (332-427) read as workflows this repository runs; none of the seven shipped workflows deploys anywhere. A bold Illustrative only caption was added above each of the nine blocks, plus one intro sentence, in the voice of the page's own excerpt captions. Closed by 792bc3dd (36.1-03). | fixed |  | 2026-09-18T05:30:53.096Z | 2026-09-18T05:30:53.356Z |
| 51 | 36 | lint-warning | src/lib.rs | 117 | The eight crate-level rustdoc allow attributes (Phase 36 register, plan 36-12): src/lib.rs:117-119, crates/paladin-llm/src/lib.rs:49, crates/paladin-ports/src/lib.rs:51-52, crates/paladin-storage/src/lib.rs:19, crates/paladin-notifications/src/lib.rs:14 hide 309 content diagnostics (ports 119, facade 108, llm 69, storage 10, notifications 3; measured 2026-09-17 at fed7b72e) beneath the ADR-0033 zero-warning bar. Kept and justified per the register's option (b) in the ADR-0033 amendment landed by b9bacc58 (36.1-12); no .rs file changed, cargo doc --workspace --no-deps still zero warning: lines. | waived | kept for v0.10.0 per the ADR-0033 amendment of 2026-09-18; owner: v0.11.0 rustdoc-suppressions phase or quick task; re-check at the v0.11.0 planning kickoff, 2026-10-16. | 2026-09-18T05:30:53.521Z | 2026-09-18T05:30:53.749Z |
| 52 | 35 | unmet-truth | docs/src/appendix/battalion-patterns-guide.md | 43 | One of four battalion-patterns-guide.md example bodies Phase 35 plan 35-09 flagged as carrying pre-existing API-shape drift (D-07 fallback): the body at line 43 fails the D-00e throwaway scratch-compile probe (examples/_scratch.rs + cargo check --example _scratch --features llm-openai) even after the OpenAIAdapter casing fix -- missing Arc/OpenAIAdapter imports, an un-awaited async .build(), and further per-body Campaign/Phalanx/ChainOfCommand builder API drift. Probed, not rewritten, per D-07 scope. Recorded in .planning/phases/36.1-deferred-items-closure/36.1-evidence/36.1-04-scratch-probe.txt. | waived | appendix sample fenced `rust,ignore`, does not compile against the shipped API (see 36.1-04 probe); Owner: v0.11.0 docs-currency pass. Re-check: that milestone's discuss step. | 2026-09-18T05:30:53.920Z | 2026-09-18T05:30:54.146Z |
| 53 | 35 | unmet-truth | docs/src/appendix/battalion-patterns-guide.md | 134 | One of four battalion-patterns-guide.md example bodies Phase 35 plan 35-09 flagged as carrying pre-existing API-shape drift (D-07 fallback): the body at line 134 fails the D-00e throwaway scratch-compile probe (examples/_scratch.rs + cargo check --example _scratch --features llm-openai) even after the OpenAIAdapter casing fix -- missing Arc/OpenAIAdapter imports, an un-awaited async .build(), and further per-body Campaign/Phalanx/ChainOfCommand builder API drift. Probed, not rewritten, per D-07 scope. Recorded in .planning/phases/36.1-deferred-items-closure/36.1-evidence/36.1-04-scratch-probe.txt. | waived | appendix sample fenced `rust,ignore`, does not compile against the shipped API (see 36.1-04 probe); Owner: v0.11.0 docs-currency pass. Re-check: that milestone's discuss step. | 2026-09-18T05:30:54.314Z | 2026-09-18T05:30:54.536Z |
| 54 | 35 | unmet-truth | docs/src/appendix/battalion-patterns-guide.md | 232 | One of four battalion-patterns-guide.md example bodies Phase 35 plan 35-09 flagged as carrying pre-existing API-shape drift (D-07 fallback): the body at line 232 fails the D-00e throwaway scratch-compile probe (examples/_scratch.rs + cargo check --example _scratch --features llm-openai) even after the OpenAIAdapter casing fix -- missing Arc/OpenAIAdapter imports, an un-awaited async .build(), and further per-body Campaign/Phalanx/ChainOfCommand builder API drift. Probed, not rewritten, per D-07 scope. Recorded in .planning/phases/36.1-deferred-items-closure/36.1-evidence/36.1-04-scratch-probe.txt. | waived | appendix sample fenced `rust,ignore`, does not compile against the shipped API (see 36.1-04 probe); Owner: v0.11.0 docs-currency pass. Re-check: that milestone's discuss step. | 2026-09-18T05:30:54.731Z | 2026-09-18T05:30:54.994Z |
| 55 | 35 | unmet-truth | docs/src/appendix/battalion-patterns-guide.md | 354 | One of four battalion-patterns-guide.md example bodies Phase 35 plan 35-09 flagged as carrying pre-existing API-shape drift (D-07 fallback): the body at line 354 fails the D-00e throwaway scratch-compile probe (examples/_scratch.rs + cargo check --example _scratch --features llm-openai) even after the OpenAIAdapter casing fix -- missing Arc/OpenAIAdapter imports, an un-awaited async .build(), and further per-body Campaign/Phalanx/ChainOfCommand builder API drift. Probed, not rewritten, per D-07 scope. Recorded in .planning/phases/36.1-deferred-items-closure/36.1-evidence/36.1-04-scratch-probe.txt. | waived | appendix sample fenced `rust,ignore`, does not compile against the shipped API (see 36.1-04 probe); Owner: v0.11.0 docs-currency pass. Re-check: that milestone's discuss step. | 2026-09-18T05:30:55.190Z | 2026-09-18T05:30:55.444Z |
| 56 | 38 | lint-warning | crates/paladin-core/src/platform/container/cost.rs |  | Pre-existing rustdoc broken_intra_doc_links (Cost/CurrencyCode/PriceRow unresolved in module doc comment); introduced by plan 38-02, out of scope for 38-04, logged to phase deferred-items.md | fixed | Closed by Phase 57 (57-11, D-05): cargo doc -p paladin-ai-core --no-deps prints 0 warning lines and cargo doc --workspace --all-features --no-deps with RUSTDOCFLAGS set to -D warnings exits 0 on 7ab20afba (first measured in 55-CORRECTNESS-EVIDENCE.md); see 57-REGISTER-EVIDENCE.md | 2026-09-26T02:43:14.297Z | 2026-11-04T22:11:52.312Z |
| 57 | 40 | deviation | docs/src/deployment-topologies/http-service-host.md |  | 40-03: plan Task 2 negated grep '^\\s*api_keys\\s*:' over src/application/cli is a false positive on a Rust parameter (env.rs:22); intent verified by refined grep, not fixed | waived | Plan-text issue, not a code defect: 40-03's negated acceptance grep '^\\s*api_keys\\s*:' over src/application/cli matched a Rust parameter 'api_keys: &HashMap<K, String>' in src/application/cli/templates/env.rs; the intent (the onboarding template emits no tenantless api_keys YAML key) was verified by a refined grep in 40-03 and the template needed no change. Waived in 40-06 as directed by the phase orchestrator. | 2026-09-29T00:00:16.256Z | 2026-09-29T11:49:59.820Z |
| 58 | 40 | deviation | crates/paladin-web/src/thread_controller.rs |  | (Phase 40 D-14 deferral, T-40-23) The /v1/threads routes -- GET /threads (lists every thread), GET /threads/{id}, GET /threads/{id}/state, GET /threads/{id}/history, POST /threads/{id}/resume, POST /threads/{id}/fork, DELETE /threads/{id} -- are not tenant-scoped because threads carry no tenant, so an authenticated principal can enumerate another tenant's threads and read their Waypoint state and history although that tenant's /runs routes answer 404. Closing condition: record a tenant on the thread (or derive it from the thread's runs) and route every /threads/{id}* handler through one shared visibility gate like run_controller::load_visible_run. Owner: Phase 41 planning if allowance enforcement needs thread ownership, else a v0.11 hygiene phase. | fixed | Closed by Phase 53 (plans 53-03 and 53-04, ADR-0063): every /v1/threads/{id} route enters load_visible_thread and a thread belongs to the tenant of its latest run; evidence thread_controller::tests::every_thread_id_route_hides_foreign_threads_behind_the_missing_thread_404 and the list_threads_ tests (53-TENANT-EVIDENCE.md). | 2026-09-29T11:49:59.678Z | 2026-10-31T14:18:13.197Z |
| 59 | 40 | deviation | .project/current-exports.txt |  | (40-06 Task 2) The plan's acceptance grep for RunReadScope/TenantId in .project/current-exports.txt cannot pass by the tool's design: cargo-public-api lists a re-exported foreign-crate module as one 'pub use paladin::core::platform::container::principal' line (exactly as the existing cost and treasury_ledger lines), never its items. The refreshed baseline does carry every facade-visible Phase 40 item (execute_scoped, execute_stream_scoped, ApiKeyConfig.tenant, BearerTokenAuthConfig.tenant, AuthConfig::validate, the principal re-export, cancel's Option<principal::PrincipalRef>) and make api-surface exits 0. Plan-text issue, not a code defect; left open for the operator to waive. | waived | Tool-design limitation, not a defect: cargo-public-api lists the re-exported principal module as a single pub-use line, so item-level names cannot appear in current-exports.txt. Every facade-visible Phase 40 item is present in the baseline (execute_scoped, execute_stream_scoped, ApiKeyConfig.tenant, AuthConfig::validate, principal re-export); the 40-06 SUMMARY records the measured evidence. | 2026-09-29T11:49:59.952Z | 2026-09-29T12:16:51.627Z |
| 60 | 45 | deviation | src/application/services/run/worker.rs |  | Closing condition of row 31 (WR-02) is met: run_agent's success and failure return paths now bind the live event bus, emit through map_trace_event (RunStarted/NodeStarted/NodeFinished/RunFinished via a per-run TraceDispatcher) and enqueue webhook deliveries via webhook_delivery_for_outcome; the pinning test is inverted to agent_kind_run_with_a_webhook_enqueues_a_delivery, with agent_kind_run_streams_done_live and agent_kind_run_emits_exactly_one_terminal_event as sibling evidence. Row 31 itself stays waived (only open->fixed\|waived transitions exist). Phase 45 plan 45-02 (PLAT-08). | fixed |  | 2026-09-29T22:37:02.721Z | 2026-09-29T22:37:06.572Z |
| 61 | 45 | deviation | .planning/phases/45-rustfs-swap-platform-observability-deviations/45-BENCH-EVIDENCE.md |  | Amends row 35 (Phase 28 tracing-overhead deviation): OBS-05 re-measure at Phase 45 point C, paladin::trace target enabled, after the D-17 fixes (enablement guard, per-thread buffer reuse, CompositeSink last-child move) did NOT meet the <=3% bar: log_sink +19.36%, composite +16.19% against a 120.00us untraced baseline (maintainer's machine, 2026-09-30, 45-BENCH-EVIDENCE.md; Verdict: AMEND). Serialisation-skipped _target_off rows still cost +16.24%/+18.57%, so the remaining cost is not serialisation. Amended closing condition: accepted-pending at +19.36%/+16.19% after the D-17 fixes, 2026-09-30, 45-BENCH-EVIDENCE.md; the maintainer accepts this figure at Phase 45 UAT, then gsd-tools windows waive <id> with the acceptance text. The I/O-bound re-scope stays deferred (no I/O-bound bench added in Phase 45, D-19). Row 35 itself stays waived. | waived | Maintainer accepted at Phase 45 UAT (test 4, 2026-09-30): +19.36% (log_sink) / +16.19% (composite) tracing overhead at point C recorded as the new figure in place of the <=3% PRD 07 bar; remaining cost sits in the dispatcher/sink path, not serialisation; I/O-bound re-scope stays deferred per D-19. | 2026-09-30T16:44:57.003Z | 2026-09-30T19:52:30.554Z |
| 62 | 41 | deviation | config.example.yml |  | The config loader performs no ${VAR} expansion (pinned by src/config/treasurer.rs::yaml_env_placeholder_is_not_expanded; no expansion code exists under src/ or crates/), so the http.auth.api_keys[].key: "${PALADIN_API_KEY_CI}" examples in config.example.yml (lines 161, 165) and k8s/server/configmap.yaml (lines 36, 40; its header also claims the server expands them at load time) would load the literal placeholder as the key value unless the deployment substitutes it before the file is read. Closing condition: document the substitution step or replace the examples with env-override guidance. Owner: Phase 46 docs currency. | fixed | Closed by Phase 54 (plans 54-01, 54-02, 54-06; FIRST-01): a key containing ${ is refused at config load naming the entry (validate_refuses_an_unexpanded_placeholder_key; boot path build_auth_config_refuses_an_unexpanded_placeholder_key); config.example.yml ships api_keys: [] with commented key: "" entries (shipped_example_* tests); the k8s/server config is a Secret with key: "" entries and configmap.yaml is retired; Docker and compose mount a literal-key config. No expansion path was added. Evidence: 54-FIRST-EVIDENCE.md. | 2026-10-03T22:52:46.178Z | 2026-11-01T01:19:43.391Z |
| 63 | 41 | deviation | crates/paladin-storage/migrations/sqlite/010_add_run_schedule_created_by.sql |  | Schedules created before Phase 41 have a NULL created_by (run_schedules.tenant_id and api_key_id both NULL) and keep firing unattributed and ungated by any allowance (D-08). Closing condition: an operator re-creates them through POST /v1/schedules so the creator is stamped; a backfill and PATCH re-assignment of created_by are deferred ideas in 41-CONTEXT. | fixed | Closed by Phase 53 (plan 53-06, TENANT-10, MIGRATION 11.8): boot now logs one warn naming every schedule with no recorded creator, proven by run_api_wiring::tests::schedule_scan_reports_every_unattributed_schedule_ascending_in_one_line; operators re-create them via POST /v1/schedules, no backfill is claimed. | 2026-10-03T23:46:40.147Z | 2026-10-31T14:18:13.284Z |
| 64 | 42 | deviation | src/application/services/run/worker.rs |  | D-08: worker-dispatched Runnable::Agent runs write no Waypoint, so a Treasurer-halted agent-kind run cannot be forked from a checkpoint; it is resumed by a fresh POST /v1/runs that re-executes from the start, and the HTTP agent routes have no run row at all. ALLOW-03 continue-from-checkpoint is met on the engine path and not applicable by construction on the agent loop. | waived | Re-homed: owner=Treasurer maintainers (next feature milestone roadmap), revisit=when worker-dispatched agent-kind runs gain a Waypoint or ALLOW-03 is re-scoped for the agent loop, basis=ADR-0057 D-08 (agent-loop no-Waypoint contract) and v0.11.1 inventory section H. Accepted contract under Phase 57 D-03 and D-00e: a halted agent-kind run resumes by a fresh POST /v1/runs. | 2026-10-07T00:52:04.918Z | 2026-11-04T22:34:11.831Z |
| 65 | 42 | deviation | src/application/services/treasurer/guard.rs |  | D-01 (ADR-0057): the mid-run boundary check is a check-only balance read with no reservation, so runs admitted in the same instant can all start and each one halts at its first boundary after the allowance is exhausted; overshoot is bounded to one superstep's spend per run (not per principal). Owner: the Treasurer maintainers; rationale: a reservation hold per superstep would need an estimate rule ADR-0057 records as missing, so the race is accepted and bounded rather than prevented. Closing condition: the deferred per-superstep reservation hold ships, or an operator sizes each ceiling with headroom for concurrent runs times one superstep. | waived | Re-homed: owner=Treasurer maintainers (next feature milestone roadmap), revisit=a per-superstep reservation hold with an estimate rule is designed, basis=ADR-0057 D-01 (check-only mid-run boundary) and v0.11.1 inventory section H. Accepted contract under Phase 57 D-03 and D-00e: overshoot stays bounded to one superstep of spend per run. | 2026-10-07T02:02:07.590Z | 2026-11-04T22:34:12.091Z |
| 66 | 42 | deviation | src/application/services/paladin/paladin_execution_service.rs |  | G2 (ADR-0057 group e, D-12, 42-01 option-b gate): a true streamed execute/stream call is one provider call with no after_model, so the derived budget cannot cut it mid-flight; admission (including the model_unpriced and zero-budget refusals) is its only gate and its overshoot is that one streamed call. Under the recorded option-b its terminal done carries an informational halt_reason when the terminal usage crossed the derived figure (a crossing report, not a halt: the call had already finished; implemented in 42-08), and is otherwise unchanged, so the done is NOT byte-identical in all cases; D-12's 'the agent stream's terminal done carries the same object' holds for the buffered fallback always and for a true stream when its terminal usage crossed the figure. Owner: the Treasurer maintainers; closing condition: mid-stream usage accounting that can cut a single streamed call. | waived | Re-homed: owner=Treasurer maintainers (next feature milestone roadmap), revisit=a provider streaming path reports usage mid-stream or ADR-0057 group e is reopened, basis=ADR-0057 group e (G2, D-12, 42-01 option-b) and v0.11.1 inventory section H. Accepted contract under Phase 57 D-03 and D-00e: the overshoot of a true streamed call is that one call. | 2026-10-07T02:02:07.736Z | 2026-11-04T22:34:12.187Z |
| 67 | 42 | deviation | crates/paladin-battalion/src/engine/settlement.rs |  | G15: a graph Paladin node on a model with no treasurer.pricing row settles nothing (an unpriced call has no cost and nothing is fabricated, D-00c), so the superstep-boundary check cannot see that node's spend and an allowance cannot bound it; workflow assistants are not refused at admission for an unpriced model (only agent routes and agent-kind runs are, 422 model_unpriced). Owner: the operator; rationale: pricing is operator-supplied configuration and the engine has no source for a price it was not given. Operators must price every model a metered principal can reach; closing condition: a pricing-coverage check at graph registration, deferred. | fixed | Fixed by Phase 67 (plans 67-02, 67-06, 67-14), superseding the Phase 55 waiver: workflow node models are checked at admission, create/publish and boot when the Treasurer is active and reported otherwise | 2026-10-07T02:02:08.278Z | 2026-12-14T14:01:32.752Z |
| 68 | 48 | unrun-verify | Makefile |  | 48-09: make security (cargo-audit, cargo-deny) not run locally, tools absent; CI Security Audit and License & Dependency Policy jobs are red on the branch before and after Phase 48 with Cargo.lock unchanged | fixed | Closed by Phase 57 (57-01, 57-11, D-05): make security exits 0 on 4b115d511 after the RUSTSEC-2026-0429 row (both legs, advisories ok, bans ok, licenses ok, sources ok); CI Security Audit job 126917997616 and License & Dependency Policy job 126917997392 succeeded in run 41927940508 on 4b115d511; see 57-REGISTER-EVIDENCE.md | 2026-10-14T00:14:54.346Z | 2026-11-04T23:19:40.919Z |
| 69 | 48 | unrun-verify | scripts/coverage.sh |  | 48-09: workspace coverage percentage not measured locally (no Docker daemon, no object store, 3 GB free); CI Coverage job passed the 82 percent gate on dcbcb63 but its figure was not retrievable (artifact download denied) | fixed | Closed by Phase 57 (57-11, D-05): CI Coverage job 126153522434 succeeded in run 41703614636 on d9a48cfc6 (after the 48-09 cause) and passed the 82 percent gate with 92.74 percent measured on 70657919 (47-CI-EVIDENCE.md) and 92.79 percent locally in Phase 56 (DOGF-05); pushed head 4b115d511: Coverage job 126917997573 succeeded in run 41927940508 and measured 92.86 percent (172187 of 185431 lines); see 57-REGISTER-EVIDENCE.md | 2026-10-14T00:14:54.479Z | 2026-11-04T22:38:20.907Z |
| 70 | 50 | unrun-verify | Cargo.toml |  | 50-01: full 'cargo test --workspace' not run to completion: the workspace test build exhausted the sandbox disk quota (No space left on device while linking); targeted verifies all passed instead (provider_swap_matrix --features llm-all, paladin-llm --all-features --lib 651 tests, cargo clippy --all-targets --features llm-all -D warnings, cargo fmt --check, make check-consumer-surface, make api-surface) | fixed |  | 2026-10-15T14:44:02.279Z | 2026-10-16T21:57:01.717Z |
| 71 | 50 | skipped-test | tests/provider_swap_matrix.rs |  | 50-01: 19 provider_swap_matrix cases are #[ignore = 'red until plan 50-NN'] by design (50-03: 7, 50-05: 3, 50-12: 7, 50-13: 1, 50-14: 1); each fixing plan must un-ignore the cases it names; none may remain ignored at phase close | fixed |  | 2026-10-15T14:44:02.458Z | 2026-10-16T21:57:01.844Z |
| 72 | 50 | unrun-verify | Makefile | 367 | 50-02: make clean-code stops at lint-shell (shellcheck not installed in the sandbox); fmt, clippy -D warnings and workspace check passed separately | fixed |  | 2026-10-15T16:23:35.635Z | 2026-10-16T21:57:01.946Z |
| 73 | 50 | unrun-verify | src/infrastructure/web/run_api_wiring.rs | 2369 | Wave 1 post-merge gate (plans 50-02, 50-04): cargo test --workspace --lib --bins passes 1348 tests but build_run_api_persists_no_run_traces_by_default and build_run_api_persists_run_traces_when_trace_persist_is_set fail with 'the run never reached a terminal status' (10 s worker deadline). Reproduced identically at the pre-wave-1 commit 28b6a69b in a throwaway worktree, so it is pre-existing and sandbox-specific, not a Phase 50 regression; CI on the pushed branch is the proof of record. | fixed | Closed by Phase 55 plan 55-09 (TESTS-01, D-08): build_run_api_persists_run_traces_when_trace_persist_is_set and build_run_api_persists_no_run_traces_by_default inject a scripted PaladinPort through the crate-private build_run_api_with_engine_port seam and pass with every proxy variable and OPENAI_API_KEY unset; see 55-CORRECTNESS-EVIDENCE.md Hermetic and flake proofs. | 2026-10-15T17:13:24.980Z | 2026-11-01T19:15:36.078Z |
| 74 | 50 | deviation | crates/paladin-llm/src/compat/engine.rs |  | 50-12: vendor total_tokens not copied into TokenUsage (D-02 invariant kept; plan truth 'never recomputed' unimplemented); owner decision pending | fixed |  | 2026-10-16T16:30:20.647Z | 2026-10-19T00:23:33.046Z |
| 75 | 50 | deviation | crates/paladin-llm/src/openai/adapter.rs |  | 50-16 closeout: the OpenAI adapter sends max_tokens, which gpt-5.4-nano (the probed default model) rejects with HTTP 400 (it wants max_completion_tokens; 50-SEED-PROBE.md probe 11). The ModelProfile has no field for the token-limit parameter name. Carried unfixed from 50-06, 50-08 and 50-09; documented in the Switching providers page and the CHANGELOG known limitations. Needs an owner decision on the profile field or an adapter fix | fixed |  | 2026-10-16T21:57:02.053Z | 2026-10-17T18:32:44.959Z |
| 76 | 50 | deviation | crates/paladin-llm/src/kimi/adapter.rs |  | 50-16 closeout: the Kimi adapter-wide fallback profile (temperature Fixed(1.0), top_p Fixed(0.95), declared range (1.0, 1.0)) comes from the 2026-08-22 measurement and contradicts the 2026-10-15 probe (kimi-k2.6 and kimi-k3 accept only 0.6 and reject top_p). Applies to unseeded Kimi ids only; carried unreconciled from 50-06 and 50-15; labelled unverified on the Switching providers page. Owner decision pending | fixed |  | 2026-10-16T21:57:02.159Z | 2026-10-17T18:55:35.713Z |
| 77 | 50 | deviation | crates/paladin-llm/src/grok/adapter.rs |  | G-50-5a remainder (c): Grok's vendor-computed cost_in_usd_ticks and num_sources_used are not parsed or compared with the Treasurer price; owner-accepted deferral, 2026-10-17, kept open; plan 50-22's probe (live_vendor_smoke --usage, 50-USAGE-PROBE.md) recorded the cross-check data; closing condition: parse both fields on the Grok wire and compare cost_in_usd_ticks with the Treasurer price under the ADR-0061 visibility rule, with fixture tests | waived | Re-homed: owner=DF3NDR, revisit=when the Grok adapter parses cost_in_usd_ticks and num_sources_used and compares them with the Treasurer price, basis=ADR-0061 and milestone decision B9 (cross-check data in 50-USAGE-PROBE.md). Owner-accepted vendor-cost deferral of 2026-10-17, kept under Phase 57 D-03 and D-00e. | 2026-10-19T00:23:33.273Z | 2026-11-04T22:34:12.371Z |
| 78 | 50 | deviation | crates/paladin-ports/src/output/spend_scope.rs |  | 50-REVIEW WR-03 (G-50-5a remainder (b)): a hopped-past fallback bill reached ATTEMPT_SPEND only when its whole model call returned, so a Battalion attempt dropped by its deadline or idle bound while a later hop was in flight was not charged for the earlier hop's billed refusal; commit 0cdbc302 documented it as a limit; closing condition: the bill is priced and counted into the attempt scope at its hop, proven by paused-clock drop tests (plan 50-32). | fixed |  | 2026-10-19T13:00:16.400Z | 2026-10-19T15:50:15.480Z |
| 79 | 50.1 | deviation | .planning/phases/50.1-consumer-surface-readiness/50.1-SEED-PROBE.md |  | 50.1-07: probe was run by Claude at operator direction in the devcontainer (plan assumed an operator-machine run); grok-4.7 and 7 default-rejected candidates are not measured end to end and must not be seeded | waived | Re-homed: owner=DF3NDR, revisit=an operator-machine seed-probe run before the next model-seed change, basis=50.1-SEED-PROBE.md (probe run in the devcontainer at operator direction). grok-4.7 and the 7 default-rejected candidates stay unseeded until measured end to end (Phase 57 D-03, D-00e). | 2026-10-20T16:26:47.433Z | 2026-11-04T22:34:12.491Z |
| 80 | 46 | todo | crates/paladin-battalion/src/engine/superstep.rs |  | Deferred debt line (ROADMAP tech-debt list): oversized service files. Measured 2026-10-24 with wc -l: engine/superstep.rs 16,018 raw / ~5,363 production (first #[cfg(test)] mod at line 5364); engine/mod.rs 14,324 / ~3,251 (test module from line 3258 plus three cfg(test) import lines); paladin_execution_service.rs 10,858 / ~4,419 (ten cfg(test) modules, first at line 4382). The audit's 2,757 / 2,294 / 1,840 figures were for since-reshaped files. | waived | Waived at Phase 46 (D-18): decomposition is a multi-phase refactor with no requirement behind it and no consumer-visible effect; deferred as a candidate phase for the next milestone's roadmap. Figures are measured, raw and production-only, so the debt is not overstated. | 2026-10-24T13:47:00.421Z | 2026-10-24T13:47:07.513Z |
| 81 | 46 | todo | benches/engine_benchmarks.rs |  | Deferred debt line: clone/lock-contention work (383 .clone() calls and nine orchestrator locks at ingest), previously blocked on benchmark evidence. | waived | Waived at Phase 46 (D-19): the benchmark blocker is gone -- benches/engine_benchmarks.rs (bench_waypoint_save, bench_superstep_cost, bench_superstep_cost_sink_variants) and benches/config_benchmarks.rs exist and run. No benchmark attributes a regression to cloning or lock wait; this is not proof that no contention exists. The one standing overhead, the accepted tracing cost in WINDOWS rows 35/61 (+19.36% log_sink / +16.19% composite against a 120.00us untraced baseline, row 61), sits in the dispatcher/sink path, the first place a clone, channel or lock cost would show and the first place to look. Re-open when a bench regression is attributed to cloning or lock wait. | 2026-10-24T13:47:11.673Z | 2026-10-24T13:47:17.245Z |
| 82 | 46 | deviation | .planning/decisions/0015-core-ports-dependency-allowlist.md |  | Deferred debt line: paladin-core / paladin-ports dependency allowlists (declared 6 / 7, shipping 14 / 10 at ingest). Fixed: ADR-0015 rebaselined to the measured sets with the purity invariant; Phase 46 (D-20/D-21) re-measured 14 / 12 (log added to paladin-ports, ADR-0015 amendment 2026-10-24) and pinned them with scripts/check-dependency-allowlist.sh in make check-gates and CI's cargo-deny job. | fixed |  | 2026-10-24T13:47:17.331Z | 2026-10-24T13:47:20.422Z |
| 83 | 52 | unrun-verify | .github/workflows/ci.yml |  | actionlint not runnable in sandbox; CI Workflow Lint job gates the 52-01 ci.yml edits (A-52-03) | fixed | Closed by Phase 57 (57-11, D-05): CI Workflow Lint job 124029754795 succeeded in run 41045889697 on PR 61 merge 84686acfb and job 124670697434 succeeded in main run 41246424413 on 8b23cb4c5, both after the 52-01 ci.yml edits (be5867729, bd1665e4b); pushed head 4b115d511: Workflow Lint job 126917997309 succeeded in run 41927940508; see 57-REGISTER-EVIDENCE.md | 2026-10-28T19:29:42.085Z | 2026-11-04T22:38:21.015Z |
| 84 | 52 | unrun-verify | .github/workflows/ci.yml |  | actionlint not installed in sandbox; 52-06 ci.yml edits (labeled type, e2e/publish-dry-run conditions) await CI Workflow Lint job | fixed | Closed by Phase 57 (57-11, D-05): CI Workflow Lint job 124670697434 succeeded in main run 41246424413 on 8b23cb4c5 and job 126363067412 succeeded in branch run 41765477891 on 69de7c285, both containing the 52-06 ci.yml edits (2644b974c); pushed head 4b115d511: Workflow Lint job 126917997309 succeeded in run 41927940508; see 57-REGISTER-EVIDENCE.md | 2026-10-29T01:38:56.452Z | 2026-11-04T22:38:21.123Z |
| 85 | 53 | deviation | crates/paladin-web/src/thread_controller.rs | 815 | 53-REVIEW WR-01, owner-accepted follow-up (53-UAT test 2): a run row with UnknownSchemaVersion on any tenant's thread falls into the Err(other) arm of visible_thread_page and aborts the walk, so every non-admin GET /v1/threads returns 500 until the row is repaired (likely after a downgrade). Fix: skip-and-log UnknownSchemaVersion in the list walk like Serialization; consider making it hideable in run_repo_error_for_scope. Proposed owner: Phase 55 (correctness fixes). | fixed | Closed by Phase 57 (57-03, 57-04, D-02): on d0b0022ec thread_controller::tests::list_threads_skips_a_newer_schema_thread_for_a_tenant and newer_schema_owner_row_hides_the_thread_from_a_tenant ok (cargo test -p paladin-web --lib thread_controller::, 56 passed); owner rule recorded in ADR-0063 and MIGRATION by 57-04; see 57-REGISTER-EVIDENCE.md | 2026-10-31T17:57:36.525Z | 2026-11-04T22:38:21.236Z |
| 86 | 53 | deviation | crates/paladin-web/src/thread_controller.rs | 739 | 53-REVIEW WR-02, owner-accepted follow-up (53-UAT test 2): the latest-run lookup uses list(limit: 1), and the SQLite/Postgres list decodes limit+1 rows, so one corrupt OLDER run row returns Serialization and locks tenant A out of its own thread (404 on every gated route, 500 for Admin and on submit/fork via ensure_thread_visible in submission.rs:289). Fix: a port method that reads exactly the newest run (LIMIT 1), used in both places. Proposed owner: Phase 55 (correctness fixes). | fixed | Closed by Phase 57 (57-02, 57-03, D-02): on d0b0022ec owner_run_for_thread_decodes_only_the_owner_row ok on the in-memory and SQLite legs, the PostgreSQL owner-query shape guard ok, and http_surface_tests::thread_owner_is_the_earliest_attributed_run_over_sqlite ok; see 57-REGISTER-EVIDENCE.md | 2026-10-31T17:57:36.623Z | 2026-11-04T22:38:21.352Z |
| 87 | 53 | deviation | crates/paladin-core/src/platform/container/principal.rs | 325 | 53-REVIEW WR-03, owner-accepted follow-up (53-UAT test 2): thread ownership is the latest run's submitted_by, so an Admin fork/submit onto tenant A's thread, or an unattributed (schedule-fired, submitted_by None) run, transfers or hides the thread and tenant A gets 404 on a thread it created. Matches SPEC AC-04 as written. Fix: derive ownership from the first or earliest attributed run, or keep the original tenant's attribution on admin forks; at minimum document the transfer in ADR-0063 and parley-and-chronicle.md. Proposed owner: Phase 55 (correctness fixes). | fixed | Closed by Phase 57 (57-02, 57-03, D-02): on d0b0022ec owner_run_for_thread_ignores_later_admin_and_unattributed_runs and owner_run_for_thread_returns_the_earliest_attributed_run ok on the in-memory and SQLite legs, thread_controller admin_run_on_a_tenant_thread_does_not_move_its_owner and unattributed_run_on_a_tenant_thread_does_not_move_its_owner ok, and submission::tests::submit_guard_reads_the_owner_run_not_the_newest_run ok; see 57-REGISTER-EVIDENCE.md | 2026-10-31T17:57:36.724Z | 2026-11-04T22:38:21.456Z |
| 88 | 45 | deviation | src/application/services/run/worker.rs | 1995 | 45-REVIEW WR-05 (found live by the Phase 57 sweep, D-14): persist_failure stores the agent/engine failure text verbatim on the run row and the failed-persist warn! logs it, so a provider response body or key embedded in an error reaches GET /v1/runs/{id} and the log; worker_tests pinned the raw marker as readable. Fix: redact then bound (plan 57-05). | fixed | Closed by Phase 57 (57-05, D-14): on d0b0022ec worker_tests::bounded_run_error_redacts_before_bounding and agent_kind_run_emits_exactly_one_terminal_event ok (cargo test --lib --features web-server, fix commit 43d740c34); see 57-REGISTER-EVIDENCE.md | 2026-11-04T14:12:20.397Z | 2026-11-04T22:38:21.559Z |
| 89 | 41 | deviation | src/infrastructure/web/run_api_wiring.rs | 1352 | 41-REVIEW WR-05 (found live by the Phase 57 sweep, D-14): an operator webhook configured without a secret (or with APP_TREASURER_ALLOWANCE_WEBHOOK_SECRET="") is signed with the empty key, so X-Paladin-Signature authenticates nothing, and boot gives no signal. Fix: empty is absent plus one boot warning (plan 57-05). | fixed | Closed by Phase 57 (57-05, D-14): on d0b0022ec config::treasurer::tests::empty_env_operator_webhook_secret_is_treated_as_absent and run_api_wiring::tests::operator_webhook_secret_warning_line_names_the_key_and_never_the_url and operator_webhook_secret_warning_line_is_silent_with_a_secret ok (fix commit d26c871d8); see 57-REGISTER-EVIDENCE.md | 2026-11-04T14:19:23.050Z | 2026-11-04T22:38:21.665Z |
| 90 | 45 | deviation | crates/paladin-storage/src/minio.rs | 551 | 45-REVIEW CR-01 (found live by the Phase 57 sweep, D-14): list_files passes ListOptions.limit to rust-s3 Bucket::list as the delimiter, so the limit is ignored and every key containing the limit's digits is rolled into CommonPrefixes and dropped; health_check repeats it. Fix: list_page with max_keys plus continuation (plan 57-06). | fixed | Closed by Phase 57 (57-06, 57-11, D-14): minio::tests::list_request_sends_the_limit_as_max_keys_never_as_a_delimiter ok on d0b0022ec (fix commit b5ba82365); CI Integration Tests job 126917997844 in run 41927940508 on 4b115d511 ran test_list_files_honours_limit_and_drops_no_keys ok against RustFS; see 57-REGISTER-EVIDENCE.md | 2026-11-04T16:13:05.569Z | 2026-11-04T23:19:41.120Z |
| 91 | 45 | deviation | crates/paladin-storage/src/minio.rs | 999 | 45-REVIEW WR-02 (found live by the Phase 57 sweep, D-14): every non-2xx S3 response reaches callers as HttpFailWithBody and the map_err closures format it with Display, embedding the raw body (access-key id, request detail) in FileStorageError text. Fix: one s3_err_summary helper (plan 57-06). | fixed | Closed by Phase 57 (57-06, D-14): on d0b0022ec minio::tests::s3_err_summary_never_echoes_the_response_body and retry_exhaustion_text_never_echoes_the_response_body ok (cargo test -p paladin-storage --features s3 --lib, fix commit 6d0de8905); see 57-REGISTER-EVIDENCE.md | 2026-11-04T16:16:35.635Z | 2026-11-04T22:38:21.770Z |
| 92 | 45 | deviation | crates/paladin-storage/src/minio.rs | 1008 | 45-REVIEW WR-01 (found live by the Phase 57 sweep, D-14): upload_part / complete_multipart_upload / abort_multipart_upload rustdoc claims rust-s3 auto-aborts a rejected part; with fail-on-err that branch is unreachable, so callers who trust the doc leak open multipart uploads. Fix: correct the docs (plan 57-06). | fixed | Closed by Phase 57 (57-06, D-14): doc-only fix 6d0de8905, the rustdoc on upload_part, complete_multipart_upload and abort_multipart_upload says a rejected part leaves the upload open and the caller must abort (read on d0b0022ec), and RUSTDOCFLAGS set to -D warnings cargo doc --workspace --all-features --no-deps exits 0 on 7ab20afba with no code change since; see 57-REGISTER-EVIDENCE.md | 2026-11-04T16:16:35.722Z | 2026-11-04T22:38:21.875Z |
| 93 | 45 | deviation | tests/integration/file_storage_integration_tests.rs | 407 | 45-REVIEW WR-03 (found live by the Phase 57 sweep, D-14): the presigned-URL test converts reqwest::Error with ? and its Display includes the full signed URL (X-Amz-Credential, X-Amz-Signature), so a connection failure prints a live presigned URL into CI logs. Fix: map every reqwest error with without_url (plan 57-06). | fixed | Closed by Phase 57 (57-06, 57-11, D-14): the integration target compiles with --features integration-tests,s3-storage on d0b0022ec (fix commit ac7841931, five without_url sites); CI Integration Tests job 126917997844 in run 41927940508 on 4b115d511 ran test_presigned_urls ok; see 57-REGISTER-EVIDENCE.md | 2026-11-04T16:19:09.532Z | 2026-11-04T23:19:41.268Z |
| 94 | 51 | deviation | src/application/services/paladin/paladin_builder.rs | 1202 | 51-REVIEW WR-01 (found live by the Phase 57 sweep, D-14): effort_refusal renders the whole LlmError into a ConfigurationError, so a check_reasoning error carrying vendor text (ProcessingError, ProviderError message), forwarded unchanged by FallbackLlmAdapter, reaches the caller unredacted. Fix: a fixed per-variant label, no payload (plan 57-12). | fixed | Closed by Phase 57 (57-12, D-14): on d0b0022ec effort_refusal_renders_only_the_error_kind_for_a_failed_check and effort_refusal_through_a_fallback_chain_renders_only_the_error_kind and effort_refusal_for_an_unsupported_parameter_names_model_provider_value_and_reason ok (cargo test --lib --features web-server effort_refusal_, fix commit f55ff310e); see 57-REGISTER-EVIDENCE.md | 2026-11-04T18:38:31.139Z | 2026-11-04T22:38:21.980Z |
| 95 | 45 | deviation | src/application/services/run/worker.rs | 1793 | 45-REVIEW WR-04 (found live by the Phase 57 sweep, D-14): run_agent emits the terminal RunFinished (Completed at :1793, Failed at :1844) before update_status/record_outcome/ack and before persist_failure, whose repository-error branch nacks, so subscribers, the herald and the trace see done or error for a run whose row stays running and is redelivered. Fix: emit only after the durable write and ack, on every exit (plan 57-13). | fixed | Closed by Phase 57 (57-13, D-14): on d0b0022ec the five worker_tests cases agent_completion_whose_status_write_fails and outcome_write_fails and ack_fails and agent_failure_whose_persist_fails and agent_budget::agent_kind_halt_whose_outcome_write_fails emit no terminal event ok (cargo test --lib --features web-server _emits_no_terminal_event, fix commit 2d15a0bdd); see 57-REGISTER-EVIDENCE.md | 2026-11-04T18:59:44.917Z | 2026-11-04T22:38:22.087Z |
| 96 | 45 | deviation | src/application/services/run/worker.rs | 1838 | 45-REVIEW WR-06 (found live by the Phase 57 sweep, D-14): the run_agent Err arm emits NodeFinished with TokenUsage::default() and cost None, so a failed agent run reports zero usage and no cost to RunFinished, the herald and the persisted trace although its loop billed calls before failing. Fix: read the run's ATTEMPT_SPEND scope on the Err arm (plan 57-13). | fixed | Closed by Phase 57 (57-13, D-14): on d0b0022ec worker_tests::failed_agent_run_reports_the_spend_it_incurred_before_failing and failed_agent_run_with_no_billed_call_reports_zero_spend ok, plus agent_loop_cost_tests::non_llm_failure_after_billed_calls_reports_their_spend ok (fix commit 25536a97c); see 57-REGISTER-EVIDENCE.md | 2026-11-04T19:04:46.983Z | 2026-11-04T22:38:22.195Z |
| 97 | 41 | deviation | src/application/services/treasurer/mod.rs | 251 | 41-REVIEW WR-01 (found live by the Phase 57 sweep, D-14): a won once-per-window operator allowance notice is lost with no recovery when enqueue_operator_delivery fails (logged and swallowed, the notice row is not given back) or when the submission or confirm future is dropped before confirm or abandon completes. Fix: give back on enqueue failure, cancellation-safe confirm and abandon, a submission drop guard (plan 57-14). | fixed | Closed by Phase 57 (57-14, D-14): on d0b0022ec treasurer::tests::enqueue_failure_gives_the_notice_back_so_the_next_admission_wins_it and confirm_completes_when_its_caller_is_dropped_mid_enqueue ok and submission::tests::a_submission_dropped_before_its_row_is_written_gives_the_notice_back and a_submission_dropped_after_its_row_is_written_confirms_the_notice ok (fix commits e4563971a and 78951d7ec); see 57-REGISTER-EVIDENCE.md | 2026-11-04T19:43:48.535Z | 2026-11-04T22:38:22.304Z |
| 98 | 43 | deviation | crates/paladin-llm/src/cadence.rs | 291 | 43-REVIEW WR-05 (found live by the Phase 57 sweep, D-14): minimum_delay returns err.retry_after() unfiltered, so Retry-After 0, a past HTTP-date or a zero reset reaches CadencePolicy::delay_for as Some(0) and opens a zero-length gate with the streak incremented; a gateway answering every 429 with Retry-After 0 disables pacing. Fix: a zero provider delay is no provider delay (plan 57-15). | fixed | Closed by Phase 57 (57-15, D-14): on d0b0022ec cadence::tests::a_zero_retry_after_gates_at_least_the_base_delay and a_past_http_date_retry_after_gates_at_least_the_base_delay and a_zero_reset_gates_at_least_the_base_delay and repeated_zero_delay_429s_escalate_the_streak and a_nonzero_retry_after_below_base_is_still_honoured_exactly ok (cargo test -p paladin-llm --lib cadence::, 35 passed, fix commit 5adfda4d9); see 57-REGISTER-EVIDENCE.md | 2026-11-04T20:34:28.135Z | 2026-11-04T22:38:22.412Z |
| 99 | 43 | deviation | crates/paladin-llm/src/cadence.rs | 275 | 43-REVIEW WR-04 (found live by the Phase 57 sweep, D-14): note_failure awaits record_rate_limited inline after the provider's 429, so a caller future dropped in the Redis round trip (outer timeout, run cancel, grace-deadline abort) never records the 429 and the fleet keeps sending into the limit. Fix: record in a spawned task the caller awaits (plan 57-15). | fixed | Closed by Phase 57 (57-15, D-14): on d0b0022ec cadence::tests::a_429_is_recorded_when_the_generate_future_is_dropped_mid_record and a_429_is_recorded_when_the_stream_future_is_dropped_mid_record ok (fix commit a10f57c7e); see 57-REGISTER-EVIDENCE.md | 2026-11-04T20:51:02.196Z | 2026-11-04T22:38:22.520Z |
| 100 | 43 | deviation | crates/paladin-storage/src/node_cache/redis.rs | 306 | 43-REVIEW WR-01 (found live by the Phase 57 sweep, D-14): the node-cache fence marker TTL max(2 x entry ttl, 1 h) can outlive the cadence fencing counter max(10 x lock ttl, 1 h); for an entry ttl above 30 min the counter expires first, the next lock restarts at token 1 and put_fenced silently refuses every valid write until the marker expires. Fix: one shared definition and a marker capped below the counter (plan 57-16). | fixed | Closed by Phase 57 (57-16, 57-11, D-14): fence_marker_never_outlives_the_counter_that_numbers_it ok on d0b0022ec (fix commit f0898155f, test commit aec444449); CI Redis Node Cache Contract Suite job 126917997409 in run 41927940508 on 4b115d511 ran fenced_write_after_the_counter_expires_is_accepted ok with no SKIP line (21 passed, 0 failed); see 57-REGISTER-EVIDENCE.md | 2026-11-04T21:14:43.257Z | 2026-11-04T23:19:41.387Z |
| 101 | 38 | deviation | crates/paladin-core/src/platform/container/cost.rs | 147 | 38-REVIEW WR-01 (found live by the Phase 57 sweep, D-14): Cost::new and Add/AddAssign still accept a negative amount and the Cost rustdoc does not say so (latent: no current producer builds a negative Cost) | waived | Re-homed: owner=owner (am0rfu5@protonmail.com), revisit=when any producer can build a negative Cost (refunds, credits), basis=38-REVIEW WR-01; register row 38 WR-01 (latent: no current producer builds a negative Cost). Class other, waived at the 57-10 triage (option-a, D-14) on 2026-11-04 and re-homed under Phase 57 D-03. | 2026-11-04T22:34:42.640Z | 2026-11-04T22:34:42.727Z |
| 102 | 38 | deviation | crates/paladin-llm/src/pricing.rs | 69 | 38-REVIEW WR-02 (found live by the Phase 57 sweep, D-14): the unpriced-model warning capacity is a fixed process-wide 256 (only a suppressed log line) | waived | Re-homed: owner=owner (am0rfu5@protonmail.com), revisit=when multi-tenant pricing or hot price reload is added, basis=38-REVIEW WR-02; pricing.rs doc comment (D-08, process-wide dedup is deliberate). Class other, waived at the 57-10 triage (option-a, D-14) on 2026-11-04 and re-homed under Phase 57 D-03. | 2026-11-04T22:34:42.817Z | 2026-11-04T22:34:42.915Z |
| 103 | 51 | deviation | src/infrastructure/web/agent_host.rs | 201 | 51-REVIEW WR-02 (found live by the Phase 57 sweep, D-14): check_block_reasoning is a hand-rolled copy of the check_reasoning verdict and the fallback-hint wording lives in three places (verdicts agree on is_ok, wording and maintenance drift only) | waived | Re-homed: owner=owner (am0rfu5@protonmail.com), revisit=next change to check_reasoning or the reasoning refusal wording, basis=51-REVIEW WR-02; register row 51 WR-02 (verdicts agree on is_ok, wording and maintenance drift only). Class other, waived at the 57-10 triage (option-a, D-14) on 2026-11-04 and re-homed under Phase 57 D-03. | 2026-11-04T22:34:42.997Z | 2026-11-04T22:34:43.078Z |
| 104 | 41 | deviation | src/infrastructure/web/run_api_wiring.rs | 1106 | 41-REVIEW WR-02 (found live by the Phase 57 sweep, D-14): a transient DNS failure on the optional operator webhook host refuses boot | waived | Re-homed: owner=owner (am0rfu5@protonmail.com), revisit=when boot-time DNS availability is reported as an operator issue, basis=41-REVIEW WR-02; T-41-38 (fail-closed at boot is the recorded intent, the send-time guard re-checks). Class other, waived at the 57-10 triage (option-a, D-14) on 2026-11-04 and re-homed under Phase 57 D-03. | 2026-11-04T22:34:43.161Z | 2026-11-04T22:34:43.245Z |
| 105 | 41 | deviation | src/config/treasurer.rs | 865 | 41-REVIEW WR-03 (found live by the Phase 57 sweep, D-14): an unparsable APP_TREASURER_ALLOWANCE_WARN_AT is silently ignored | waived | Re-homed: owner=owner (am0rfu5@protonmail.com), revisit=next configuration-docs pass over docs/src/getting-started/configuration.md lines 405-416, basis=41-REVIEW WR-03; MIGRATION M-B-38 (an unparsable env value is ignored, project-wide convention). Class other, waived at the 57-10 triage (option-a, D-14) on 2026-11-04 and re-homed under Phase 57 D-03. | 2026-11-04T22:34:43.328Z | 2026-11-04T22:34:43.415Z |
| 106 | 41 | deviation | src/application/services/treasurer/mod.rs | 289 | 41-REVIEW WR-04 (found live by the Phase 57 sweep, D-14): the operator delivery is scheduled with the store clock and claimed with the process clock | waived | Re-homed: owner=owner (am0rfu5@protonmail.com), revisit=when a PostgreSQL store clock skew is observed on operator notices, basis=41-REVIEW WR-04; register row 41 WR-04 (bounded delay of a best-effort alert). Class other, waived at the 57-10 triage (option-a, D-14) on 2026-11-04 and re-homed under Phase 57 D-03. | 2026-11-04T22:34:43.501Z | 2026-11-04T22:34:43.588Z |
| 107 | 43 | deviation | docs/src/getting-started/configuration.md | 632 | 43-REVIEW WR-02 (found live by the Phase 57 sweep, D-14): the docs and the CadenceConfig module docs say enabled: false restores the previous behaviour, which no longer retries a 429 | waived | Re-homed: owner=owner (am0rfu5@protonmail.com), revisit=next docs pass (a two-sentence fix), basis=43-REVIEW WR-02; crates/paladin-llm/CHANGELOG.md lines 295-301. Class other, waived at the 57-10 triage (option-a, D-14) on 2026-11-04 and re-homed under Phase 57 D-03. | 2026-11-04T22:34:43.672Z | 2026-11-04T22:34:43.755Z |
| 108 | 43 | deviation | crates/paladin-storage/src/node_cache/redis.rs | 160 | 43-REVIEW WR-07 (found live by the Phase 57 sweep, D-14): the node-cache fence marker key {entry key}:fence can collide with an entry key (unreachable from in-tree key producers) | waived | Re-homed: owner=owner (am0rfu5@protonmail.com), revisit=when a caller can hand-compose a NodeCacheKey, or the marker key is next changed, basis=43-REVIEW WR-07; ADR-0058 line 273 (marker location, unreachable from in-tree key producers). Class other, waived at the 57-10 triage (option-a, D-14) on 2026-11-04 and re-homed under Phase 57 D-03. | 2026-11-04T22:34:43.839Z | 2026-11-04T22:34:43.922Z |
| 109 | 61 | unmet-truth | src/application/services/run/worker.rs | 1229 | Known defect (found by plan 61-07 fault matrix): a failed or errored AwaitingInput park write makes the redelivery run a plain engine resume on the AwaitingInput Waypoint, which the engine refuses, so record_engine_failure turns the parked run Failed (both fault modes, graph route). Pinned by known_defect_graph_awaiting_input_park_write_fault_fails_the_parked_run | fixed |  | 2026-12-04T22:19:33.122Z | 2026-12-07T00:33:04.722Z |
| 110 | 61 | unmet-truth | src/application/services/run/worker.rs | 1438 | Known defect (found by plan 61-07 fault matrix): a clear_pending_responses write that changes nothing after resume_with already completed the thread makes the redelivery call resume_with on a Completed thread, the engine refuses, and a completed run is recorded Failed. Pinned by known_defect_graph_resume_clear_write_fault_before_apply_fails_a_completed_run | fixed |  | 2026-12-04T22:19:33.232Z | 2026-12-07T00:33:04.817Z |
| 111 | 68 | unrun-verify | .planning/phases/68-local-embeddings-pr-68/68-HUMAN-RUNBOOK.md |  | EMBED-10 real-weights run, token/vector checks, outbound-connection check and CI coverage figure await a person (68-HUMAN-EVIDENCE.md absent) | open |  | 2026-12-15T02:00:33.096Z |  |
| 112 | 69 | unrun-verify | .planning/phases/69-credential-config-hygiene/69-VALIDATION.md |  | A1: News API acceptance of the X-Api-Key header not checked against the provider (newsapi.org blocked) | open |  | 2026-12-16T22:45:42.170Z |  |
| 113 | 69 | unrun-verify | k8s/server/worker-deployment.yaml |  | Worker manifests never rendered or applied to a cluster (no kubectl, helm or kustomize); HYG-04 rests on the structural gate | open |  | 2026-12-16T22:45:44.577Z |  |
| 114 | 69 | unrun-verify | .github/workflows/ci.yml |  | 69-18 (G-69-3): CI jobs Code Quality and Docker Integration Tests not yet read on a commit containing cc4a8a3f (no Docker daemon in the execution environment); Docker Integration Tests is unconfirmed until that run is green | open |  | 2026-12-22T20:14:21.543Z |  |
| 115 | 70.1 | stub | src/application/cli/commands/muster.rs | 161 | analyze_task_with_llm calls no provider; --provider and --model change nothing (pre-existing; todo 2026-12-31-muster-has-no-llm-analysis-and-no-execute, Phase 71) | waived | Re-homed: owner=repo maintainer, revisit=Phase 71, basis=owner ruling of 2027-01-01 ("Approve grouping", group B18 of the phase 70.1 open-defect triage: defer to Phase 71); todo .planning/todos/pending/2026-12-31-muster-has-no-llm-analysis-and-no-execute.md. Not accepted as final behaviour. | 2026-12-31T16:14:56.916Z | 2027-01-01T18:44:00.168Z |
| 116 | 70.1 | stub | src/application/cli/commands/muster.rs | 467 | execute_battalion runs nothing; --execute saves the file and ends with exit code 2 (pre-existing; todo 2026-12-31-muster-has-no-llm-analysis-and-no-execute, Phase 71) | waived | Re-homed: owner=repo maintainer, revisit=Phase 71, basis=owner ruling of 2027-01-01 ("Approve grouping", group B18 of the phase 70.1 open-defect triage: defer to Phase 71); todo .planning/todos/pending/2026-12-31-muster-has-no-llm-analysis-and-no-execute.md. Not accepted as final behaviour. | 2026-12-31T16:14:57.066Z | 2027-01-01T18:44:00.383Z |
| 117 | 70.1 | stub | src/application/cli/commands/muster.rs | 437 | muster 'Edit configuration?' opens no editor and keeps the generated text (pre-existing; documented in cli-muster.md) | waived | Re-homed: owner=repo maintainer, revisit=Phase 71, basis=owner ruling of 2027-01-01 ("Approve grouping", group B18 of the phase 70.1 open-defect triage: defer to Phase 71); todo .planning/todos/pending/2026-12-31-muster-has-no-llm-analysis-and-no-execute.md. Not accepted as final behaviour. | 2026-12-31T16:14:57.178Z | 2027-01-01T18:44:00.552Z |
| 118 | 70.1 | deviation | src/application/cli/commands/arsenal.rs | 256 | arsenal list and arsenal test panic on a long non-ASCII tool description (pre-existing, found by plan 70.1-07, not fixed) | fixed |  | 2026-12-31T19:08:48.883Z | 2027-01-01T18:44:00.772Z |
| 119 | 70.1 | unmet-truth | docs/src/appendix/cli-onboarding.md |  | DOCS-17 left Pending by 70.1-09: the sample screens and prose of steps 1 to 4 still describe what the onboarding wizard does not do | fixed | 70.1 gap closure, gap 1 (2027-01-01): steps 1 to 4 and 6 of the page, the step 5 prompt, the step 7 screen and the troubleshooting section were rewritten from onboarding.rs and from runs of the built binary through a pseudo-terminal. The all-keys-validated lines come from code and unit tests only. DOCS-17 awaits re-verification. | 2026-12-31T20:18:13.123Z | 2027-01-01T01:26:37.068Z |

````json
[
  {
    "id": 1,
    "kind": "unmet-truth",
    "phase": "01",
    "file": ".planning/ledgers/milestone-01.md",
    "line": null,
    "description": "REQ-battalion-result-v1 (Epic 4 FR-4.2, cited in ADR-0002's Considered Options as 'superseded by the shipped superset') has no row anywhere in the Milestone 1 ledger's Epic 4 table, even though REQUIREMENTS.md's original ledger body carried it as 'Variant (group 4)'. Plan 01-08 Task 2's subset-check safety gate caught this and HALTED per the plan's explicit instruction rather than reducing REQUIREMENTS.md's Milestone 1 body to a pointer at an incomplete destination.",
    "status": "fixed",
    "reason": "",
    "recorded_at": "2026-07-31T13:22:57.385Z",
    "resolved_at": "2026-07-31T14:46:37.492Z"
  },
  {
    "id": 2,
    "kind": "deviation",
    "phase": "03",
    "file": "crates/paladin-storage/src/redis.rs",
    "line": null,
    "description": "Live-server code paths of redis.rs (everything reaching through self.conn) remain uncovered by unit tests; deferred with reason, owner Phase 15 (PIPE), exerciser tests/integration/redis_queue_integration_test.rs (requires Docker)",
    "status": "waived",
    "reason": "Predates the v0.9.0 tag (Phase 03, filed 2026-08-02) and shipped inside v0.9.0 as accepted debt per .planning/milestones/v0.9.0-MILESTONE-AUDIT.md (status: tech_debt, 0 critical blockers). What remains unproven: redis.rs's live-server code paths reaching through self.conn are still exercised only by tests/integration/redis_queue_integration_test.rs, which requires Docker and has never run in this devcontainer; owner remains Phase 15 (PIPE) per the row's own text.",
    "recorded_at": "2026-08-02T15:41:28.892Z",
    "resolved_at": "2026-09-10T01:58:05.756Z"
  },
  {
    "id": 3,
    "kind": "deviation",
    "phase": "07",
    "file": ".project/Milestone_5-Workspace-Decomposition/Epic_2/prd-paladin-ports-extraction.md",
    "line": null,
    "description": "Task 3's requested single combined commit for ADR-0016 + PRD annotation was split into two atomic commits (9e8db80, 71ea46e) per standard task_commit_protocol; both files present, no content impact.",
    "status": "waived",
    "reason": "Predates the v0.9.0 tag (Phase 07, filed 2026-08-06) and shipped inside v0.9.0 as accepted debt per .planning/milestones/v0.9.0-MILESTONE-AUDIT.md (status: tech_debt, 0 critical blockers). Nothing remains unproven: this is a process note (a requested single combined commit was split into two atomic commits, 9e8db80 and 71ea46e, per standard task_commit_protocol) with confirmed no content impact; the row was simply never triaged before v0.9.0 shipped.",
    "recorded_at": "2026-08-06T18:09:04.871Z",
    "resolved_at": "2026-09-10T01:58:05.936Z"
  },
  {
    "id": 4,
    "kind": "deviation",
    "phase": "07",
    "file": ".project/Milestone_5-Workspace-Decomposition/Epic_2/prd-paladin-ports-extraction.md",
    "line": null,
    "description": "No fabricated 3rd strikethrough correction for CONTEXT.md D-08(5)'s anticipated section-1 Milestone 1/Epic 2 cross-reference — re-verified absent from live tree (matches ADR-0014's own flagged drift); acceptance criterion expecting >=3 strikethrough lines not met by design.",
    "status": "waived",
    "reason": "Predates the v0.9.0 tag (Phase 07, filed 2026-08-06) and shipped inside v0.9.0 as accepted debt per .planning/milestones/v0.9.0-MILESTONE-AUDIT.md (status: tech_debt, 0 critical blockers). Nothing remains unproven: the anticipated third strikethrough correction was re-verified absent from the live tree at filing time (matching ADR-0014's own flagged drift) -- the row documents an acceptance criterion expecting >=3 strikethrough lines that was not met by design, not an outstanding defect.",
    "recorded_at": "2026-08-06T18:09:08.207Z",
    "resolved_at": "2026-09-10T01:58:06.102Z"
  },
  {
    "id": 5,
    "kind": "unrun-verify",
    "phase": "14",
    "file": "Cargo.toml",
    "line": null,
    "description": "cargo test --workspace not run to completion for 14-01: system-wide disk exhaustion (830G/875G used, 0 avail on /workspace mount) blocked full workspace compile; targeted plan <verify> commands (paladin-ai lib config::agents, paladin-web full suite, paladin-server binary build, openapi drift guard, check-api-surface.sh) all passed",
    "status": "waived",
    "reason": "Predates the v0.9.0 tag (Phase 14, filed 2026-08-12) and shipped inside v0.9.0 as accepted debt per .planning/milestones/v0.9.0-MILESTONE-AUDIT.md (status: tech_debt, 0 critical blockers). What remains unproven: a full cargo test --workspace for plan 14-01 was never re-run after the system-wide disk exhaustion (830G/875G used) that blocked it at filing time; only the plan's own targeted <verify> commands (paladin-ai lib config::agents, paladin-web full suite, paladin-server binary build, openapi drift guard, check-api-surface.sh) are confirmed passing.",
    "recorded_at": "2026-08-12T16:51:08.832Z",
    "resolved_at": "2026-09-10T01:58:06.265Z"
  },
  {
    "id": 6,
    "kind": "unrun-verify",
    "phase": "14",
    "file": "N/A (workspace-wide)",
    "line": null,
    "description": "14-04: full 'cargo test --workspace' not run — shared /workspace mount at 99%25 (13G free), matching 14-01's documented disk-exhaustion condition; the plan's own targeted verify (cargo test --bin paladin-server --features web-server, cargo fmt --check, cargo clippy --all-targets --features web-server -- -D warnings) all ran to completion and passed",
    "status": "waived",
    "reason": "Predates the v0.9.0 tag (Phase 14, filed 2026-08-12) and shipped inside v0.9.0 as accepted debt per .planning/milestones/v0.9.0-MILESTONE-AUDIT.md (status: tech_debt, 0 critical blockers). What remains unproven: a full cargo test --workspace for plan 14-04 was never re-run after the shared /workspace mount's disk-pressure condition (13G free) that blocked it at filing time; only the plan's own targeted verify commands (paladin-server binary tests, cargo fmt --check, cargo clippy -D warnings) are confirmed passing.",
    "recorded_at": "2026-08-12T17:13:58.989Z",
    "resolved_at": "2026-09-10T01:58:06.436Z"
  },
  {
    "id": 7,
    "kind": "deviation",
    "phase": "14",
    "file": "CHANGELOG.md",
    "line": null,
    "description": "14-08's acceptance criterion expected >=2 'BREAKING' lines under the dated 0.8.0 section in root CHANGELOG.md; only 1 is present. 14-01 split the phase's two consumer-break BREAKING entries across root CHANGELOG.md (config-key rename) and crates/paladin-web/CHANGELOG.md (AgentAuthConfig field + OpenAPI scheme rename), one per file, per 14-01-SUMMARY.md's own D4 verification and this plan's own instruction to leave per-crate changelogs untouched. Both breaks are documented with a BREAKING entry and cite ADR-0040; only the single-file grep count in the plan's acceptance criteria was miscalibrated.",
    "status": "waived",
    "reason": "Predates the v0.9.0 tag (Phase 14, filed 2026-08-12) and shipped inside v0.9.0 as accepted debt per .planning/milestones/v0.9.0-MILESTONE-AUDIT.md (status: tech_debt, 0 critical blockers). Nothing remains unproven: the acceptance criterion's >=2-BREAKING-lines-in-one-file expectation was miscalibrated -- 14-01-SUMMARY.md's own D4 verification confirms the phase's two consumer-break BREAKING entries were correctly split one per file across root CHANGELOG.md and crates/paladin-web/CHANGELOG.md, both citing ADR-0040.",
    "recorded_at": "2026-08-12T18:05:57.086Z",
    "resolved_at": "2026-09-10T01:58:06.593Z"
  },
  {
    "id": 8,
    "kind": "unrun-verify",
    "phase": "15.1",
    "file": "SECURITY-EXCEPTIONS.md",
    "line": null,
    "description": "Plan 15.1-01 Task 2's inline verify python one-liner (block-split regex over the machine-readable register) fails with a pre-existing TOML parse error on the LAST exception block, because its lookahead doesn't stop before the trailing markdown code fence -- reproduced against the pre-edit file too, unrelated to this task's new row. Substituted an isolated per-block parse of just the new RUSTSEC-2026-0249 row (11/11 fields present) plus the real repo guard scripts/check-advisory-register.sh (exit 0) as equivalent proof.",
    "status": "waived",
    "reason": "Predates the v0.9.0 tag (Phase 15.1, filed 2026-08-14) and shipped inside v0.9.0 as accepted debt per .planning/milestones/v0.9.0-MILESTONE-AUDIT.md (status: tech_debt, 0 critical blockers). What remains unproven: the inline verify python one-liner's pre-existing lookahead bug over SECURITY-EXCEPTIONS.md's trailing markdown fence was never fixed or re-run; the substituted isolated per-block parse of the new RUSTSEC-2026-0249 row plus scripts/check-advisory-register.sh (exit 0) stands as the equivalent proof on record, not a re-run of the original check.",
    "recorded_at": "2026-08-14T00:49:21.261Z",
    "resolved_at": "2026-09-10T01:58:06.758Z"
  },
  {
    "id": 9,
    "kind": "unrun-verify",
    "phase": "15.1",
    "file": ".github/workflows/ci.yml",
    "line": null,
    "description": "Task 1 acceptance criterion 'git diff | grep -c \"^[+-].*cargo \"' returns 4 not 0 -- matches step *name* text ('Cache cargo registry' etc.) removed by the migration, not actual cargo invocations. Verified via 'run: cargo' scoped grep returning 0 changed invocations.",
    "status": "waived",
    "reason": "Predates the v0.9.0 tag (Phase 15.1, filed 2026-08-14) and shipped inside v0.9.0 as accepted debt per .planning/milestones/v0.9.0-MILESTONE-AUDIT.md (status: tech_debt, 0 critical blockers). Nothing remains unproven: the acceptance criterion's grep counted CI step *name* text ('Cache cargo registry' etc.) removed by the migration, not actual cargo invocations; the scoped 'run: cargo' grep returning 0 changed invocations was already performed and is the correct verification.",
    "recorded_at": "2026-08-14T14:22:48.884Z",
    "resolved_at": "2026-09-10T01:58:06.922Z"
  },
  {
    "id": 10,
    "kind": "unrun-verify",
    "phase": "15.1",
    "file": ".github/workflows/integration-tests.yml",
    "line": null,
    "description": "Task 2's first automated verify literally asserts survivors=={pre-commit.yml} after migration, but integration-tests.yml (3 hand-rolled cache blocks) is still present -- deletion is plan 15.1-05's job, not yet executed in this wave, exactly per this plan's own Recorded discretion resolutions section. Substituted an assertion expecting survivors=={pre-commit.yml, integration-tests.yml}, both counts matching (1 and 3 respectively).",
    "status": "waived",
    "reason": "Predates the v0.9.0 tag (Phase 15.1, filed 2026-08-14) and shipped inside v0.9.0 as accepted debt per .planning/milestones/v0.9.0-MILESTONE-AUDIT.md (status: tech_debt, 0 critical blockers). What remains unproven: integration-tests.yml's three hand-rolled cache blocks were still present at filing time by design (deletion deferred to plan 15.1-05); whether 15.1-05 actually removed them afterward was never re-checked against this row.",
    "recorded_at": "2026-08-14T14:22:56.039Z",
    "resolved_at": "2026-09-10T01:58:07.111Z"
  },
  {
    "id": 11,
    "kind": "unrun-verify",
    "phase": "15.1",
    "file": ".github/workflows/ci.yml",
    "line": null,
    "description": "Task 2 acceptance criterion 'grep -rc restore-keys ci.yml feature-flags.yml release.yml' returns 0 for ci.yml -- returns 2, both from pre-existing prose comments in the examples job (added by plan 15.1-01, lines ~268/271) explaining why a restore-keys fallback alone is insufficient, not an actual YAML restore-keys: key. Verified via structural YAML walk: no step's with block contains a restore-keys key in any of the three files.",
    "status": "waived",
    "reason": "Predates the v0.9.0 tag (Phase 15.1, filed 2026-08-14) and shipped inside v0.9.0 as accepted debt per .planning/milestones/v0.9.0-MILESTONE-AUDIT.md (status: tech_debt, 0 critical blockers). Nothing remains unproven: the 2 grep matches for restore-keys in ci.yml are pre-existing prose comments (lines ~268/271) explaining why a restore-keys fallback alone is insufficient, not actual YAML restore-keys keys; the structural YAML walk confirming no step's with-block contains the key was already performed.",
    "recorded_at": "2026-08-14T14:23:03.057Z",
    "resolved_at": "2026-09-10T01:58:07.279Z"
  },
  {
    "id": 12,
    "kind": "unrun-verify",
    "phase": "17",
    "file": "tests/integration/ollama_docker_test.rs",
    "line": null,
    "description": "Ollama Docker-gated Tier 2 suite (17-07 Task 2) authored and proven to compile/clippy-clean/skip-gracefully, but never run against a real Ollama server -- no Docker daemon in the execution sandbox. Runtime behavior (generate/generate_stream/get_available_models/validate_model against real qwen2.5:0.5b) is unverified.",
    "status": "fixed",
    "reason": "Resolved 2026-08-23 by a CI run on the pushed branch. The orchestrator queried the GitHub check-runs API directly for commit 76b859d (the SHA it pushed) rather than relying on a report: 44 checks success, 3 skipped, 0 failures. This is first-hand evidence at CURRENT HEAD, which is what these rows lacked -- the previously cited run was at ca211644 (2026-08-19), before ~2,160 lines of gap-closure code landed. The 'Ollama Integration Tests (live server)' job concluded success (completed 2026-08-23T16:55:44Z), exercising the Docker-gated Tier 2 suite this row recorded as unrun.",
    "recorded_at": "2026-08-17T14:17:30.134Z",
    "resolved_at": "2026-08-23T17:55:00.000Z"
  },
  {
    "id": 13,
    "kind": "unrun-verify",
    "phase": "17",
    "file": "Makefile",
    "line": null,
    "description": "17-07 Task 3: the workspace 82% line-coverage gate (make coverage) could not be run in this execution sandbox -- Redis (6380) and MinIO (9010) are unreachable because no Docker daemon is available, and the coverage target's own preflight fails fast on both. The coverage percentage with all six new adapters counted is UNMEASURED, not failing. cargo doc -p paladin-llm --no-deps (0 missing-docs warnings under the six new features) and a scoped clippy pass on touched targets were verified instead.",
    "status": "fixed",
    "reason": "Resolved 2026-08-23 by a CI run on the pushed branch. The orchestrator queried the GitHub check-runs API directly for commit 76b859d (the SHA it pushed) rather than relying on a report: 44 checks success, 3 skipped, 0 failures. This is first-hand evidence at CURRENT HEAD, which is what these rows lacked -- the previously cited run was at ca211644 (2026-08-19), before ~2,160 lines of gap-closure code landed. The 'Coverage' job concluded success (completed 2026-08-23T16:59:08Z). That job runs `cargo llvm-cov --fail-under-lines 82`, so a success conclusion IS the >=82% workspace line-coverage assertion (ADR-0006) holding against the gap-closure code -- the exact measurement this row recorded as unrun. The job emitted no percentage into its check-run output, so the pass/fail verdict is recorded here rather than a figure.",
    "recorded_at": "2026-08-17T14:17:37.112Z",
    "resolved_at": "2026-08-23T17:55:00.000Z"
  },
  {
    "id": 14,
    "kind": "deviation",
    "phase": "17",
    "file": "docker/docker-compose.test.yml",
    "line": null,
    "description": "17-07 Task 2: ollama-test healthcheck uses 'ollama list' (native /api/tags) instead of the plan's preferred curl-based /v1/models check, because curl/wget availability in the ollama/ollama:0.3.14 base image could not be verified without Docker in this sandbox. 'ollama list' is a well-precedented dependency-free healthcheck for this exact image. Compose file syntax validated via python yaml.safe_load only -- 'docker compose config' itself was never run.",
    "status": "waived",
    "reason": "Predates the v0.9.0 tag (Phase 17, filed 2026-08-17) and shipped inside v0.9.0 as accepted debt per .planning/milestones/v0.9.0-MILESTONE-AUDIT.md (status: tech_debt, 0 critical blockers). What remains unproven: the ollama-test healthcheck's use of 'ollama list' instead of a curl-based /v1/models check was never validated against a running Docker daemon in any authoring environment; 'docker compose config' itself was never run, only a python yaml.safe_load syntax check.",
    "recorded_at": "2026-08-17T14:17:46.408Z",
    "resolved_at": "2026-09-10T01:58:07.447Z"
  },
  {
    "id": 15,
    "kind": "unrun-verify",
    "phase": "17",
    "file": "crates/paladin-llm/src/gemini/adapter.rs",
    "line": null,
    "description": "Snyk code scan (per snyk_rules.instructions.md) could not be run — no Snyk MCP tool or CLI available in this worktree's runtime (no network egress); recorded as not-run, never as passed",
    "status": "waived",
    "reason": "Snyk mandate removed 2026-08-18: Snyk has no Rust coverage (SAST found 0 of 4 planted vulnerabilities that it caught in equivalent JavaScript; SCA has no Cargo support). The scan this row waits on cannot produce a meaningful result. Superseded by make security + clippy + manual credential review per .github/instructions/security.instructions.md.",
    "recorded_at": "2026-08-17T19:33:52.477Z",
    "resolved_at": "2026-08-19T13:55:48.872Z"
  },
  {
    "id": 16,
    "kind": "unrun-verify",
    "phase": "17",
    "file": "crates/paladin-llm/src/compat/engine.rs,crates/paladin-llm/src/kimi/adapter.rs,crates/paladin-llm/src/qwen/adapter.rs,crates/paladin-llm/src/grok/adapter.rs,crates/paladin-llm/src/ollama/adapter.rs,crates/paladin-llm/src/gemini/adapter.rs",
    "line": null,
    "description": "Plan 17-10 verification step 7 (Snyk code scan over the five modified WR-04 adapter files plus compat/engine.rs) was not run — snyk_code_scan MCP tool unavailable in the executor runtime",
    "status": "waived",
    "reason": "Snyk mandate removed 2026-08-18: Snyk has no Rust coverage (SAST found 0 of 4 planted vulnerabilities that it caught in equivalent JavaScript; SCA has no Cargo support). The scan this row waits on cannot produce a meaningful result. Superseded by make security + clippy + manual credential review per .github/instructions/security.instructions.md.",
    "recorded_at": "2026-08-17T20:01:16.281Z",
    "resolved_at": "2026-08-19T13:55:49.213Z"
  },
  {
    "id": 17,
    "kind": "unrun-verify",
    "phase": "17",
    "file": "crates/paladin-llm/src/gemini/adapter.rs",
    "line": null,
    "description": "Plan 17-11's verification step 7 (Snyk code scan over crates/paladin-llm/src/gemini/adapter.rs) was not run -- no snyk_code_scan MCP tool and no Snyk CLI were available in the executor's runtime (no network egress). 17-11's own SUMMARY.md recorded this as not-run, never as passed. This row is the sibling of ids 15 and 16, filed 2026-08-18 by plan 17-17 after 17-VERIFICATION.md flagged 17-11's row as missing.",
    "status": "waived",
    "reason": "Snyk mandate removed 2026-08-18: Snyk has no Rust coverage (SAST found 0 of 4 planted vulnerabilities that it caught in equivalent JavaScript; SCA has no Cargo support). The scan this row waits on cannot produce a meaningful result. Superseded by make security + clippy + manual credential review per .github/instructions/security.instructions.md.",
    "recorded_at": "2026-08-18T02:10:42.462Z",
    "resolved_at": "2026-08-19T13:55:49.665Z"
  },
  {
    "id": 18,
    "kind": "unrun-verify",
    "phase": "17",
    "file": "crates/paladin-llm/src/provider_factory.rs,tests/unit/llm/provider_factory_test.rs,crates/paladin-llm/src/openai_compatible/adapter.rs,crates/paladin-llm/src/gemini/adapter.rs,crates/paladin-llm/src/compat/engine.rs",
    "line": null,
    "description": "Plans 17-12 through 17-16 each attempted the mandated Snyk code scan (per snyk_rules.instructions.md, imported into CLAUDE.md) over the files they modified; none could run -- no snyk_code_scan MCP tool and no Snyk CLI in this environment. All five SUMMARYs (17-12-SUMMARY.md, 17-13-SUMMARY.md, 17-14-SUMMARY.md, 17-15-SUMMARY.md, 17-16-SUMMARY.md) record their scans as not-run, never as passed. Filed 2026-08-18 by plan 17-17.",
    "status": "waived",
    "reason": "Snyk mandate removed 2026-08-18: Snyk has no Rust coverage (SAST found 0 of 4 planted vulnerabilities that it caught in equivalent JavaScript; SCA has no Cargo support). The scan this row waits on cannot produce a meaningful result. Superseded by make security + clippy + manual credential review per .github/instructions/security.instructions.md.",
    "recorded_at": "2026-08-18T02:10:55.983Z",
    "resolved_at": "2026-08-19T13:55:50.375Z"
  },
  {
    "id": 19,
    "kind": "deviation",
    "phase": "17",
    "file": ".project/current-exports.txt",
    "line": null,
    "description": "The public-API surface snapshot .project/current-exports.txt was regenerated under default features only, so KimiAdapter, QwenAdapter, GrokAdapter, OllamaAdapter, GeminiAdapter and OpenAiCompatibleAdapter do not appear in it and cannot be checked for public-API drift. This is consistent with D-11's unchanged default feature set and is not itself wrong. 17-REVIEW.md records it as IN-01, non-blocking, with the suggested follow-up of generating an --features llm-all variant or documenting its absence. It was excluded from the 2026-08-18 gap-closure scope by explicit developer decision, taken in an interactive AskUserQuestion checkpoint in the orchestrating /gsd-plan-phase 17 --gaps session -- a recorded human choice, not an --auto inference -- and is therefore carried forward as accepted debt (IN-01) rather than dropped. Filed 2026-08-18 by plan 17-17.",
    "status": "waived",
    "reason": "Predates the v0.9.0 tag (Phase 17, filed 2026-08-18) and shipped inside v0.9.0 as accepted debt per .planning/milestones/v0.9.0-MILESTONE-AUDIT.md (status: tech_debt, 0 critical blockers). What remains unproven: the public-API surface snapshot .project/current-exports.txt still excludes KimiAdapter/QwenAdapter/GrokAdapter/OllamaAdapter/GeminiAdapter/OpenAiCompatibleAdapter (default-features-only regeneration); 17-REVIEW.md recorded this as IN-01, non-blocking, deliberately excluded from the 2026-08-18 gap-closure scope by an explicit interactive human decision -- carried forward as accepted debt, not re-measured here.",
    "recorded_at": "2026-08-18T02:11:05.490Z",
    "resolved_at": "2026-09-10T01:58:07.612Z"
  },
  {
    "id": 20,
    "kind": "deviation",
    "phase": "17",
    "file": "crates/paladin-llm/src/gemini/adapter.rs",
    "line": null,
    "description": "Live vendor smoke run for plan 17-18 (2026-08-22) found Gemini's generate() probe FAILS on GEMINI_DEFAULT_MODEL=gemini-2.5-flash: vendor error 'This model models/gemini-2.5-flash is no longer available to new users. Please update your code to use models/gemini-3.6-flash'. Model-list probe still PASSES (model present in live catalog), so this is a vendor-side default-model deprecation, not a regression from 17-18's CompatRequestParameters change -- Gemini is not built on CompatEngine at all and is structurally unaffected by it. Confirmed identical before and after this plan's code changes. Out of scope for 17-18 (gemini/adapter.rs not in files_modified); candidate follow-up: refresh GEMINI_DEFAULT_MODEL similarly to this plan's Grok refresh.",
    "status": "fixed",
    "reason": "Fixed by the orchestrator between waves 1 and 2 of /gsd-execute-phase 17 --gaps-only (commit 954b750). GEMINI_DEFAULT_MODEL -> gemini-3.6-flash and GEMINI_FALLBACK_MODELS -> [gemini-3.6-flash, gemini-3.5-flash], every entry verified by a live generateContent call on 2026-08-22 rather than taken from the vendor deprecation message on faith. No pro-family fallback entry: gemini-2.5-pro and gemini-3-pro-preview are retired, gemini-3.6-pro is absent from v1beta, and gemini-pro-latest / gemini-3.1-pro-preview returned quota errors on the available credential -- an unverified identifier is what this refresh exists to remove. Escalated out of follow-up status because plans 17-19, 17-21 and 17-22 each carry a must_have requiring Gemini to PASS both live probes, and 17-22 requires four vendors PASS; leaving it open would have made three downstream must_haves unachievable. Live harness after the fix: Grok PASS/PASS, Gemini PASS/PASS.",
    "recorded_at": "2026-08-22T16:29:02.316Z",
    "resolved_at": "2026-08-22T16:52:00.000Z"
  },
  {
    "id": 21,
    "kind": "unrun-verify",
    "phase": "17",
    "file": "crates/paladin-llm/src/qwen/adapter.rs",
    "line": null,
    "description": "Plan 17-21 Task 2 is BLOCKED on an Alibaba Cloud Model Studio account entitlement, not on any code defect. After Task 1 moved QWEN_DEFAULT_BASE_URL to the US (Virginia) compatible-mode endpoint, the credential authenticates there correctly -- GET /models returns 92 entries with qwen-plus present, versus invalid_api_key at the previous dashscope-intl (Singapore) default, which is the measurement that proves the reversal right. But every chat-completion invocation returns HTTP 403 {\"code\":\"Model.AccessDenied\"}. The plan's executor ruled out a stale-identifier explanation across 78 qwen-prefixed identifiers and their -us regional variants, two unrelated model families hosted on the same workspace (deepseek-v4-flash, glm-5.1), and both the OpenAI-compatible and native DashScope invocation endpoints; the orchestrator independently reproduced the same 403 on qwen-plus. Consequence: the Qwen generate() probe cannot PASS, so plan 17-21's remaining must_haves (QWEN_FALLBACK_MODELS refreshed from a live-measured catalog, the five sampling-parameter verdicts, both temperature_range endpoints) are unmeasurable, and plan 17-22's 'four vendors PASS' clause is unachievable. Note that 17-21-SUMMARY.md exists with frontmatter status: blocked, but phase-plan-index keys off file EXISTENCE, so 17-21 reads as complete to the index and will be skipped by a plain --gaps-only re-run. It is deliberately NOT marked complete in ROADMAP.md. Required human action: in the Model Studio console, for the workspace tied to DASHSCOPE_API_KEY, select US (Virginia) and activate model invocation for at least qwen-plus, clearing whatever billing/quota/terms gate the console surfaces -- the API returns only the generic Model.AccessDenied code. Verify with: cargo run -p paladin-llm --example live_vendor_smoke --features kimi,qwen,grok,gemini (DASHSCOPE_BASE_URL left unset); Qwen's generate line should read PASS. Filed 2026-08-22 by the /gsd-execute-phase 17 --gaps-only orchestrator; the developer chose to continue waves 4 and 5 with Qwen recorded as catalog-verified / invocation-blocked rather than wait.",
    "status": "fixed",
    "reason": "Resolved 2026-08-23, externally: the operator's DASHSCOPE_API_KEY was replaced with a Singapore-scoped credential (the entitlement-blocked key was Virginia-scoped and workspace-specific). Against the new key and the corrected shipped default (dashscope-intl, Singapore -- plan 17-21 gap closure), every measured request succeeded: GET /models returned 162 entries, generate() returned real completions for qwen-plus and candidate qwen3.7-plus, and all five optional sampling parameters plus both temperature_range endpoints were probed individually with no rejection below DashScope's documented [0.0, 2.0) temperature ceiling. No code change resolved this row -- it was never a code defect -- but the previously-blocked live_vendor_smoke run now exits 0 with all four vendors (Kimi, Qwen, Grok, Gemini) PASSING both probes and no DASHSCOPE_BASE_URL override, closing plan 17-22's 'four vendors PASS' clause. See 17-21-SUMMARY.md's 2026-08-23 update for the full measurement record. [Ledger normalization 2026-08-23: this row was originally written with kind \"blocker\" and status \"resolved\", neither of which is in the WINDOWS.md schema vocabulary (kinds: stub|todo|fixme|skipped-test|lint-warning|unmet-truth|unrun-verify|deviation; statuses: open|waived|fixed). The off-schema values made the whole ledger unreadable to gsd-tools. Reclassified to kind=unrun-verify (a live-vendor verification that could not be executed) and status=fixed; the substance of the record is unchanged.]",
    "recorded_at": "2026-08-22T18:05:00.000Z",
    "resolved_at": "2026-08-23T12:55:15.198Z"
  },
  {
    "id": 22,
    "kind": "unrun-verify",
    "phase": "22",
    "file": "crates/paladin-storage/src/waypoint/postgres.rs",
    "line": null,
    "description": "Postgres Tier 2 contract-suite pass against a real postgres-test service is unverified (no Docker in the execution environment); compile, lint, and the clean-skip path are proven. Run make test-integration-docker to close.",
    "status": "fixed",
    "reason": "",
    "recorded_at": "2026-09-02T00:00:49.385Z",
    "resolved_at": "2026-09-10T01:59:40.184Z"
  },
  {
    "id": 23,
    "kind": "deviation",
    "phase": "22",
    "file": "crates/paladin-battalion/src/engine/bridges.rs",
    "line": null,
    "description": "from_campaign extends the ENG-FR-19 default three-field schema with one dedicated LastWrite field per Paladin (not literally exactly three fields for this constructor) so a general DAG's concurrent fan-out siblings never hit a DispatchConflict; from_formation/from_phalanx remain exactly three fields as specified",
    "status": "waived",
    "reason": "Design deviation recorded and reasoned in 22-11-SUMMARY.md (WarGraph::from_formation/from_phalanx/from_campaign bridge constructors, Phase 22): from_campaign extends the ENG-FR-19 default three-field schema with one dedicated LastWrite field per Paladin because a single shared output field under LastWrite would hard-conflict the instant two Campaign fan-out siblings execute in the same superstep -- a structural certainty for the general-DAG case this bridge supports. from_formation and from_phalanx remain literally exactly three fields, matching ENG-FR-19 precisely; every other must-have truth and acceptance criterion (byte-for-byte golden equivalence, legacy services untouched, NodeId/fingerprint determinism, empty-list handling) is met exactly as written, including the specific 'exactly three fields' test proven against from_formation's own schema. Not an unmet FR per 29-04-SUMMARY.md/29-07-SUMMARY.md, which raise no finding against this row.",
    "recorded_at": "2026-09-02T03:29:38.826Z",
    "resolved_at": "2026-09-10T01:58:40.149Z"
  },
  {
    "id": 24,
    "kind": "deviation",
    "phase": "22",
    "file": "tests/integration/e2e_crash_resume_test.rs",
    "line": 112,
    "description": "loop_gate self-loop node made a graph entry to sidestep the Frontier::is_ready self-loop join-deadlock property, rather than fixed structurally; flagged for plan 22-16's fixture audit (acceptance 2a)",
    "status": "waived",
    "reason": "Design deviation recorded and audited in 22-16-SUMMARY.md (the per-fixture strandedness/readiness audit this row's own description names as owner): loop_gate's graph-entry arrangement in tests/integration/e2e_crash_resume_test.rs is classified 'readiness dodge', not strandedness -- Frontier::is_ready leaves a self-loop's own edge Pending until the node has run once, so a non-entry arrangement would deadlock the fixture permanently. The arrangement is kept by design; the module doc comment was corrected in 22-16 to name Frontier::is_ready as the real cause rather than removing anything. Cross-referenced by name in 29-04-SUMMARY.md's audit Section 4 as an already-open, already-scoped row -- not raised as an unmet FR by either 29-04-SUMMARY.md or 29-07-SUMMARY.md.",
    "recorded_at": "2026-09-02T18:04:03.616Z",
    "resolved_at": "2026-09-10T01:58:40.314Z"
  },
  {
    "id": 25,
    "kind": "deviation",
    "phase": "22",
    "file": "crates/paladin-battalion/src/engine/superstep.rs",
    "line": 1220,
    "description": "self_loop_graph test helper makes its looping node a graph entry to sidestep the Frontier::is_ready self-loop join-deadlock property (same root cause as e2e_crash_resume_test.rs); flagged for plan 22-16's fixture audit (acceptance 2a)",
    "status": "waived",
    "reason": "Design deviation recorded and audited in 22-16-SUMMARY.md, same root cause and disposition as WINDOWS.md row 24: the self_loop_graph test helper in crates/paladin-battalion/src/engine/superstep.rs is classified 'readiness dodge' (Frontier::is_ready's Pending-self-edge behavior), kept by design since removing the graph-entry arrangement would deadlock all three tests it backs (self_loop_runs_exactly_three_times_when_approved_on_third_visit, self_loop_never_approved_trips_node_visit_limit_at_five, self_loop_at_four_visits_does_not_trip). Cross-referenced by name in 29-04-SUMMARY.md's audit Section 4 -- not raised as an unmet FR by either 29-04-SUMMARY.md or 29-07-SUMMARY.md.",
    "recorded_at": "2026-09-02T18:04:11.984Z",
    "resolved_at": "2026-09-10T01:58:40.477Z"
  },
  {
    "id": 26,
    "kind": "unrun-verify",
    "phase": "24",
    "file": "crates/paladin-storage/src/waypoint/contract_tests.rs",
    "line": null,
    "description": "Phase 24's new Postgres Tier-2 contract-suite cases (awaiting_input_payload_round_trips, fork_of_round_trips, latest_prefers_most_recently_created_across_branches, D-02/D-14/D-15) self-skip locally (no Docker in this devcontainer) and are provable only via CI's postgres-integration job; never recorded as passed locally (D-28).",
    "status": "fixed",
    "reason": "",
    "recorded_at": "2026-09-05T08:06:14.731Z",
    "resolved_at": "2026-09-10T01:59:42.547Z"
  },
  {
    "id": 27,
    "kind": "unrun-verify",
    "phase": "24",
    "file": "Makefile",
    "line": null,
    "description": "Phase 24's gate-evidence coverage measurement used cargo llvm-cov --workspace --features web-server (87.11% line coverage, above the 82% ADR-0006 floor) rather than the canonical make coverage/scripts/coverage.sh invocation (--features integration-tests,llm-all), because Redis and MinIO are unreachable -- no Docker daemon in this devcontainer, matching the Phase 17 precedent (row 13). Not recorded as CI's official figure.",
    "status": "fixed",
    "reason": "",
    "recorded_at": "2026-09-05T08:06:30.095Z",
    "resolved_at": "2026-09-10T01:59:45.569Z"
  },
  {
    "id": 28,
    "kind": "unrun-verify",
    "phase": "25",
    "file": "crates/paladin-storage/src/node_cache/redis.rs",
    "line": null,
    "description": "RedisNodeCache Tier-2 live-server contract suite (redis_node_cache_runs_the_full_contract_suite, redis_keys_are_namespaced_by_the_configured_prefix, redis_ttl_is_set_on_the_server_not_only_in_the_payload) never executed against a real Redis server in any authoring environment -- Docker/Redis absent from devcontainer; evidence is CI-only via the new redis-cache-integration job",
    "status": "fixed",
    "reason": "",
    "recorded_at": "2026-09-05T21:18:05.117Z",
    "resolved_at": "2026-09-10T01:59:44.038Z"
  },
  {
    "id": 29,
    "kind": "deviation",
    "phase": "27",
    "file": "crates/paladin-web/src/assistant_controller.rs",
    "line": 396,
    "description": "GET /assistants merges synthetic code-registry entries only on the first page (cursor=None); a heterogeneous keyset merge across the stored repository and the in-process AgentRegistry across multiple pages is out of scope for 27-12 (documented in-code).",
    "status": "waived",
    "reason": "Design deviation documented in-code (crates/paladin-web/src/assistant_controller.rs:396) and recorded in 27-12-SUMMARY.md (Phase 27): merging synthetic code-registry entries into GET /assistants only on the first page (cursor=None) is 27-12's own stated scope boundary -- a heterogeneous keyset merge across the stored repository and the in-process AgentRegistry spanning multiple pages was explicitly out of scope. Not raised as an unmet FR by 29-04-SUMMARY.md or 29-07-SUMMARY.md.",
    "recorded_at": "2026-09-08T07:12:32.829Z",
    "resolved_at": "2026-09-10T01:58:40.653Z"
  },
  {
    "id": 30,
    "kind": "deviation",
    "phase": "27",
    "file": "scripts/sdk-smoke/smoke.ts",
    "line": null,
    "description": "TypeScript generated-client field/method names (Configuration/AssistantsApi/RunsApi) could not be verified against the real openapi-generator-cli output locally (no Java, no Docker in this devcontainer) -- CI's own sdk-clients job is the first real proof; if the generated shape differs, the fix is localized to smoke.py/smoke.ts's field access.",
    "status": "waived",
    "reason": "Design deviation recorded in 27-18-SUMMARY.md (Phase 27, which created scripts/sdk-smoke/smoke.ts and the sdk-clients CI job) and reaffirmed in 27-21-SUMMARY.md's own key-decisions note: the generated TypeScript client's field/method names (Configuration/AssistantsApi/RunsApi) cannot be verified locally against real openapi-generator-cli output (no Java, no Docker in this devcontainer); 27-21-SUMMARY.md explicitly declined to commit a local ambient-module stub for exactly this reason, since it could silently diverge from CI's real generator output. CI's sdk-clients job is the first and only real proof and 27-CI-EVIDENCE.md records it PASS (job 102125436564, run 34245093476). Not raised as an unmet FR by 29-04-SUMMARY.md or 29-07-SUMMARY.md.",
    "recorded_at": "2026-09-08T11:32:15.185Z",
    "resolved_at": "2026-09-10T01:58:40.818Z"
  },
  {
    "id": 31,
    "kind": "deviation",
    "phase": "27",
    "file": "src/application/services/run/worker.rs",
    "line": null,
    "description": "(WR-02) A run against a code-registered Runnable::Agent assistant is excluded from both the D-24 live event bus and the PLAT-FR-14 webhook delivery hook -- run_agent's two return paths write status/outcome and ack/nack directly, never reaching event_bus.bind/publish or webhook_deliveries.enqueue. Documented on the event_bus/webhook_deliveries field docs and on run_agent itself (worker.rs), mirrored in webhook/mod.rs's WebhookPayload docs and in docs/src/api-reference/platform-api.md's Webhooks Known limitations subsection, and pinned by agent_kind_run_with_a_webhook_enqueues_no_delivery (worker_tests.rs). Closing condition: wire both hooks into run_agent's two return paths (success and record_engine_failure) and invert the pinning test so it asserts a delivery IS enqueued.",
    "status": "waived",
    "reason": "(WR-02) Design deviation documented in-code and recorded in 27-23-SUMMARY.md (Phase 27): a run against a code-registered Runnable::Agent assistant is excluded from both the D-24 live event bus and the PLAT-FR-14 webhook delivery hook by run_agent's two direct-write return paths in src/application/services/run/worker.rs. Documented on the event_bus/webhook_deliveries field docs, on run_agent itself, in webhook/mod.rs's WebhookPayload docs, in docs/src/api-reference/platform-api.md's Webhooks Known limitations subsection, and pinned by agent_kind_run_with_a_webhook_enqueues_no_delivery (worker_tests.rs). Closing condition (wiring both hooks into run_agent's two return paths) remains open follow-up work, not an unmet FR per 29-04-SUMMARY.md/29-07-SUMMARY.md, which raise no finding against this row.",
    "recorded_at": "2026-09-08T13:48:16.000Z",
    "resolved_at": "2026-09-10T01:58:40.992Z"
  },
  {
    "id": 32,
    "kind": "deviation",
    "phase": "27",
    "file": "crates/paladin-web/src/run_controller.rs",
    "line": null,
    "description": "(WR-03) The three run read routes (GET /runs, GET /runs/{run_id}, GET /runs/{run_id}/webhook-deliveries) require authentication only -- RunQuery carries no caller identity and neither RunRepositoryPort::list/get nor WebhookDeliveryRepositoryPort::list_for_run applies a requester-derived filter, so any authenticated principal of any role can read every run in the deployment, including another caller's webhook target URL (secret redacted, URL not) and run_id enumeration is easier than for a random identifier since run_id is a time-ordered UUIDv7. Documented in run_controller.rs's module docs (Read scope section) and in docs/src/api-reference/platform-api.md's Authentication and scopes section. Accepted for v0.10 as a single-tenant/mutually-trusted-principal deployment model (T-27-23-02). Closing condition: a per-caller/tenant filter on RunQuery/get/list_for_run across the controller and the repository adapters.",
    "status": "waived",
    "reason": "(WR-03) Design deviation documented in-code and recorded in 27-23-SUMMARY.md (Phase 27, threat T-27-23-02): the three run read routes (GET /runs, GET /runs/{run_id}, GET /runs/{run_id}/webhook-deliveries) in crates/paladin-web/src/run_controller.rs require authentication only, with no per-caller/tenant filter on RunQuery/list/get, accepted for v0.10 as a single-tenant/mutually-trusted-principal deployment model. Documented in run_controller.rs's module docs (Read scope section) and docs/src/api-reference/platform-api.md's Authentication and scopes section. Closing condition (a per-caller/tenant filter across the controller and repository adapters) remains open follow-up work, not an unmet FR per 29-04-SUMMARY.md/29-07-SUMMARY.md.",
    "recorded_at": "2026-09-08T13:48:16.000Z",
    "resolved_at": "2026-09-10T01:58:41.161Z"
  },
  {
    "id": 33,
    "kind": "deviation",
    "phase": "28",
    "file": "src/application/services/run/events.rs",
    "line": null,
    "description": "map_trace_event's ParleyRaised->parley and RunFinished->done/error payloads keep the top-level waypoint_id/parleys/status/message field NAMES but carry null/reduced content (no prompt/choices/expires_at, no cancelled-vs-halted distinction) since TraceEvent::ParleyRaised/RunFinished do not carry that data by design (D-05); full detail still reachable via GET /threads/{id}/state.",
    "status": "waived",
    "reason": "Design deviation recorded and documented in 28-11-SUMMARY.md (Phase 28), by design per 28-CONTEXT.md D-05 (payloads are bounded by construction; values are opt-in, redacted, then capped): TraceEvent::ParleyRaised/RunFinished do not carry prompt/choices/expires_at or a cancelled-vs-halted distinction, so map_trace_event's parley/done/error payloads in src/application/services/run/events.rs keep the top-level field names but carry null/reduced content. Full detail remains reachable via GET /threads/{id}/state. Not raised as an unmet FR by 29-04-SUMMARY.md or 29-07-SUMMARY.md.",
    "recorded_at": "2026-09-09T03:42:33.069Z",
    "resolved_at": "2026-09-10T01:58:41.330Z"
  },
  {
    "id": 34,
    "kind": "stub",
    "phase": "28",
    "file": "src/application/cli/commands/run.rs",
    "line": 268,
    "description": "run_run_export: Waypoints-source + no-real-graph resolution derives no fired edges (visits only) -- empty placeholder GraphShape passed to from_waypoints when no real graph is resolved yet",
    "status": "waived",
    "reason": "Design deviation/stub recorded in 28-13-SUMMARY.md (Phase 28): run_run_export's Waypoints-source path in src/application/cli/commands/run.rs:268 derives no fired edges (visits only) when no real graph is resolved yet, passing an empty placeholder GraphShape to from_waypoints. Recorded as a known, scoped limitation in that plan's own documentation, not a silently-shipped gap. Not raised as an unmet FR by 29-04-SUMMARY.md or 29-07-SUMMARY.md.",
    "recorded_at": "2026-09-09T04:57:28.596Z",
    "resolved_at": "2026-09-10T01:58:41.503Z"
  },
  {
    "id": 35,
    "kind": "deviation",
    "phase": "28",
    "file": ".planning/phases/28-observability-tooling/28-BENCH-EVIDENCE.md",
    "line": null,
    "description": "PRD 07 acceptance 6's <=3% superstep-overhead bar with tracing on was measured and FAILED: log_sink +22.18%, composite +18.46%, against a ~110us untraced baseline (28-BENCH-EVIDENCE.md). Both genuinely fail the bar. ACCEPTED for v0.10.0 as a documented deviation (D-16) because tracing sinks are opt-in (no sink -> no overhead), trace.state_values defaults off, and the microbenchmark is all-Function-node with no LLM latency to amortise the overhead against -- so no v0.9 workflow and no default v0.10 workflow pays it. Maintainer sign-off recorded at Phase 28 close-out UAT (2026-09-09, STATE.md D-37). Follow-up: re-scope the bar to an I/O-bound superstep. Same record lives in the program acceptance audit (.project/v0.10.0/09-program-acceptance-audit.md, Accepted deviation for v0.10.0 subsection), docs/src/operations/observability.md's Known limitations bullet, and the root CHANGELOG.md's [0.10.0] Known limitations entry (plan 29-09).",
    "status": "waived",
    "reason": "ACCEPTED for v0.10.0 per 29-CONTEXT.md D-16 and STATE.md's Phase 28 close entry D-37: the maintainer signed off on this measured FAIL at Phase 28 close-out UAT (2026-09-09) rather than requiring a pre-release fix, because tracing sinks are opt-in, trace.state_values defaults off, and the microbenchmark is all-Function-node with no LLM latency to amortise the overhead against. Recorded (not re-litigated) in the program acceptance audit's Accepted deviation for v0.10.0 subsection per 29-07-SUMMARY.md. Follow-up (re-scoping the bar to an I/O-bound superstep) remains open engineering work, tracked in 29-CONTEXT.md's Deferred Ideas, not a reason to block this release.",
    "recorded_at": "2026-09-10T01:59:53.866Z",
    "resolved_at": "2026-09-10T02:00:11.423Z"
  },
  {
    "id": 36,
    "kind": "unmet-truth",
    "phase": "31",
    "file": "docs/src (workspace-wide)",
    "line": null,
    "description": "cargo doc --workspace --no-deps emits 16 pre-existing warnings (private intra-doc links, unclosed HTML tags) unrelated to ACCT-04/token accounting; see deferred-items.md Plan 31-05 entry",
    "status": "fixed",
    "reason": "",
    "recorded_at": "2026-09-15T06:23:45.171Z",
    "resolved_at": "2026-09-17T23:54:41.289Z"
  },
  {
    "id": 37,
    "kind": "deviation",
    "phase": "32",
    "file": "crates/paladin-memory/src/token_counter/mod.rs",
    "line": 3,
    "description": "Pre-existing broken intra-doc link [HeuristicTokenCounter] blocks cargo doc -p paladin-memory --features content-processing --no-deps under -D warnings; confirmed present on pre-task base commit, unrelated to plan 32-03's removal (logged in deferred-items.md)",
    "status": "fixed",
    "reason": "",
    "recorded_at": "2026-09-15T16:43:27.667Z",
    "resolved_at": "2026-09-17T23:54:41.450Z"
  },
  {
    "id": 38,
    "kind": "deviation",
    "phase": "36",
    "file": "src/application/services/paladin/paladin_execution_service.rs",
    "line": 1648,
    "description": "ToolErrorMode::FailRun builds PaladinError::ArmamentFailed.reason from raw e.to_string(), bypassing ToolResultFormatter's redact-then-bound sanitizer -- contradicts the variant's own doc comment (paladin_error.rs) promising a redacted summary; discovered by examples/agent_runtime_middleware.rs (36-08), not fixed (D-18 docs-only phase boundary)",
    "status": "fixed",
    "reason": "",
    "recorded_at": "2026-09-17T22:05:24.451Z",
    "resolved_at": "2026-09-18T05:30:55.607Z"
  },
  {
    "id": 39,
    "kind": "deviation",
    "phase": "31",
    "file": "tests/cli_isolation_test.rs",
    "line": 158,
    "description": "TEST DRY RUN DO NOT COMMIT",
    "status": "waived",
    "reason": "Executor error during plan 36.1-13: this row was minted accidentally while probing the gsd-tools windows append CLI's required-flag syntax before any mutation was intended (the tool has no dry-run mode). It is not a register defect. Owner: n/a. Re-check: none required — see 36.1-13-SUMMARY.md Deviations for the full account; the real cli_isolation register-entry row was minted separately immediately after this one.",
    "recorded_at": "2026-09-18T05:29:45.344Z",
    "resolved_at": "2026-09-18T05:30:06.030Z"
  },
  {
    "id": 40,
    "kind": "deviation",
    "phase": "31",
    "file": "",
    "line": null,
    "description": "The cli_isolation register entry (also appears in the Phase 32 register): test_cli_feature_is_not_default panicked whenever the cli feature was forced on by a whole-workspace feature union. Fixed by rewriting the guard to assert Cargo.toml's declared [features] default array instead of the build's own cfg. Closed by 45dd7603 (36.1-01).",
    "status": "fixed",
    "reason": "",
    "recorded_at": "2026-09-18T05:30:49.001Z",
    "resolved_at": "2026-09-18T05:30:49.224Z"
  },
  {
    "id": 41,
    "kind": "todo",
    "phase": "34",
    "file": ".planning/todos/pending/2026-08-13-verify-local-coverage-reproduction.md",
    "line": null,
    "description": "The container-machine coverage walk (Phase 34 register, plan 34-04 Task 2 folded todo): verify local make coverage reproduces CI's 82.39% figure via make services-up + make coverage. This devcontainer has no Docker (which docker empty); dispositioned in .planning/todos/pending/2026-08-13-verify-local-coverage-reproduction.md by 01640b59 (36.1-12), comparison target re-pointed at the Phase 37 pre-merge CI coverage run.",
    "status": "waived",
    "reason": "Owner: repo maintainer. Re-check: 2026-10-16.",
    "recorded_at": "2026-09-18T05:30:49.395Z",
    "resolved_at": "2026-09-18T05:30:49.641Z"
  },
  {
    "id": 42,
    "kind": "deviation",
    "phase": "34",
    "file": "scripts/check-public-api-examples.sh",
    "line": null,
    "description": "The public-API examples script's scope drift (Phase 34 register, plan 34-07 Task 2): scripts/check-public-api-examples.sh drifted from 76 to 101 entry points, 19 MISSING items, gate unwired from make/pre-commit/CI. Wired, refrozen at 101 and all 19 fixed across plans 36.1-05 through 36.1-11. Closed by b86a706b (36.1-11).",
    "status": "fixed",
    "reason": "",
    "recorded_at": "2026-09-18T05:30:49.861Z",
    "resolved_at": "2026-09-18T05:30:50.111Z"
  },
  {
    "id": 43,
    "kind": "unmet-truth",
    "phase": "34",
    "file": ".github/workflows/ci.yml",
    "line": 546,
    "description": "The CI examples-count comment (Phase 34 register, plan 34-08 Task 1): ci.yml:546 was recorded as stale (47 .rs files / 4 declared [[example]] targets). Verified 2026-09-18: the comment already reads 62 .rs files / 8 declared targets, matching find examples -name '*.rs' | wc -l = 62 and grep -c '^[[example]]' Cargo.toml = 8 -- Phase 36 fixed this in passing (closed-by-drift). No edit made in this phase (D-14). Closed by 09bc7d96 (Phase 36, verified in 36.1-13).",
    "status": "fixed",
    "reason": "",
    "recorded_at": "2026-09-18T05:30:50.293Z",
    "resolved_at": "2026-09-18T05:30:50.520Z"
  },
  {
    "id": 44,
    "kind": "unmet-truth",
    "phase": "34",
    "file": ".planning/PROJECT.md",
    "line": 28,
    "description": "The corpus claim about crate-level example directories (Phase 34 register, plan 34-09 Task 2 item 1): PROJECT.md said 47 .rs files under examples/, 4 declared [[example]] targets, no crate under crates/ ships its own examples/ directory -- all three stale (now 62 / 8 / paladin-llm ships examples/live_vendor_smoke.rs). Corrected in place at both occurrences. Closed by 45454138 (36.1-12).",
    "status": "fixed",
    "reason": "",
    "recorded_at": "2026-09-18T05:30:50.689Z",
    "resolved_at": "2026-09-18T05:30:50.911Z"
  },
  {
    "id": 45,
    "kind": "todo",
    "phase": "34",
    "file": ".planning/todos/pending/2026-09-13-evaluate-rustfs-replacement-for-minio.md",
    "line": null,
    "description": "The object-store adapter evaluation (Phase 34 register, plan 34-09 Task 2 item 2 folded todo): evaluate replacing MinIO with RustFS in the dev/test stack. Adapter build with parity tests, past v0.10.0 by its own text. Dispositioned in .planning/todos/pending/2026-09-13-evaluate-rustfs-replacement-for-minio.md by 01640b59 and named as a v2 candidate (FUT-10) by dcdc6138 (36.1-12).",
    "status": "waived",
    "reason": "Owner: repo maintainer. Re-check: 2026-10-16.",
    "recorded_at": "2026-09-18T05:30:51.095Z",
    "resolved_at": "2026-09-18T05:30:51.325Z"
  },
  {
    "id": 46,
    "kind": "unmet-truth",
    "phase": "35",
    "file": "docs/src/contributing/contributing-providers.md",
    "line": 272,
    "description": "The provider guide's adapter import path (Phase 35 register, plan 35-01 Task 3 item 1): contributing-providers.md lines 272 and 367 used the pre-decomposition facade module path (paladin::infrastructure::adapters::llm::myprovider_adapter). Corrected to the live per-crate layout (paladin_llm::myprovider::MyProviderAdapter) and the Step 5 pub mod declaration matched to Step 1's module name. Closed by c0661030 and 51f25050 (36.1-03).",
    "status": "fixed",
    "reason": "",
    "recorded_at": "2026-09-18T05:30:51.492Z",
    "resolved_at": "2026-09-18T05:30:51.711Z"
  },
  {
    "id": 47,
    "kind": "unmet-truth",
    "phase": "35",
    "file": "docs/src/contributing/testing-guide.md",
    "line": 96,
    "description": "The testing guide's fixture-path claim (Phase 35 register, plan 35-06): testing-guide.md's tests/ ASCII tree at line 96 and elsewhere showed fabricated file names and placed config.test.yml under fixtures/ (it lives at the repository root). Whole tree rebuilt from ls -p tests truth. Closed by 685bab79 (36.1-04).",
    "status": "fixed",
    "reason": "",
    "recorded_at": "2026-09-18T05:30:51.887Z",
    "resolved_at": "2026-09-18T05:30:52.113Z"
  },
  {
    "id": 48,
    "kind": "unmet-truth",
    "phase": "35",
    "file": "docs/src/appendix/cli-configuration.md",
    "line": 409,
    "description": "The CLI appendix's two troubleshooting entries (Phase 35 register, plan 35-07): cli-configuration.md:409 (Garrison) and :422 (Arsenal) told a reader to verify a TODO marker at a source line that no longer exists in src/application/cli/commands/agent.rs. Rewritten to name the live config key and loader wiring the agent command performs, mirroring the page's own Scheduler entry. Closed by a807c025 (36.1-03).",
    "status": "fixed",
    "reason": "",
    "recorded_at": "2026-09-18T05:30:52.298Z",
    "resolved_at": "2026-09-18T05:30:52.520Z"
  },
  {
    "id": 49,
    "kind": "unmet-truth",
    "phase": "35",
    "file": "docs/src/appendix/battalion-patterns-guide.md",
    "line": 43,
    "description": "The adapter type casing across the book (Phase 35 register, plan 35-09): OpenAiAdapter appeared mis-cased at eleven word-boundary sites across seven docs/src pages against the shipped OpenAIAdapter casing (crates/paladin-llm/src/openai/adapter.rs:280). One casing-only sweep commit corrected all eleven sites; grep -rnw OpenAiAdapter docs/src now empty. Closed by a1bd0ca5 (36.1-04).",
    "status": "fixed",
    "reason": "",
    "recorded_at": "2026-09-18T05:30:52.701Z",
    "resolved_at": "2026-09-18T05:30:52.930Z"
  },
  {
    "id": 50,
    "kind": "unmet-truth",
    "phase": "35",
    "file": "docs/src/deployment/cicd.md",
    "line": 280,
    "description": "The deployment page's uncaptioned YAML (Phase 35 register, security audit of 2026-09-17): cicd.md's Deploy to Kubernetes block (line 280) and eight Best Practices YAML fragments (332-427) read as workflows this repository runs; none of the seven shipped workflows deploys anywhere. A bold Illustrative only caption was added above each of the nine blocks, plus one intro sentence, in the voice of the page's own excerpt captions. Closed by 792bc3dd (36.1-03).",
    "status": "fixed",
    "reason": "",
    "recorded_at": "2026-09-18T05:30:53.096Z",
    "resolved_at": "2026-09-18T05:30:53.356Z"
  },
  {
    "id": 51,
    "kind": "lint-warning",
    "phase": "36",
    "file": "src/lib.rs",
    "line": 117,
    "description": "The eight crate-level rustdoc allow attributes (Phase 36 register, plan 36-12): src/lib.rs:117-119, crates/paladin-llm/src/lib.rs:49, crates/paladin-ports/src/lib.rs:51-52, crates/paladin-storage/src/lib.rs:19, crates/paladin-notifications/src/lib.rs:14 hide 309 content diagnostics (ports 119, facade 108, llm 69, storage 10, notifications 3; measured 2026-09-17 at fed7b72e) beneath the ADR-0033 zero-warning bar. Kept and justified per the register's option (b) in the ADR-0033 amendment landed by b9bacc58 (36.1-12); no .rs file changed, cargo doc --workspace --no-deps still zero warning: lines.",
    "status": "waived",
    "reason": "kept for v0.10.0 per the ADR-0033 amendment of 2026-09-18; owner: v0.11.0 rustdoc-suppressions phase or quick task; re-check at the v0.11.0 planning kickoff, 2026-10-16.",
    "recorded_at": "2026-09-18T05:30:53.521Z",
    "resolved_at": "2026-09-18T05:30:53.749Z"
  },
  {
    "id": 52,
    "kind": "unmet-truth",
    "phase": "35",
    "file": "docs/src/appendix/battalion-patterns-guide.md",
    "line": 43,
    "description": "One of four battalion-patterns-guide.md example bodies Phase 35 plan 35-09 flagged as carrying pre-existing API-shape drift (D-07 fallback): the body at line 43 fails the D-00e throwaway scratch-compile probe (examples/_scratch.rs + cargo check --example _scratch --features llm-openai) even after the OpenAIAdapter casing fix -- missing Arc/OpenAIAdapter imports, an un-awaited async .build(), and further per-body Campaign/Phalanx/ChainOfCommand builder API drift. Probed, not rewritten, per D-07 scope. Recorded in .planning/phases/36.1-deferred-items-closure/36.1-evidence/36.1-04-scratch-probe.txt.",
    "status": "waived",
    "reason": "appendix sample fenced `rust,ignore`, does not compile against the shipped API (see 36.1-04 probe); Owner: v0.11.0 docs-currency pass. Re-check: that milestone's discuss step.",
    "recorded_at": "2026-09-18T05:30:53.920Z",
    "resolved_at": "2026-09-18T05:30:54.146Z"
  },
  {
    "id": 53,
    "kind": "unmet-truth",
    "phase": "35",
    "file": "docs/src/appendix/battalion-patterns-guide.md",
    "line": 134,
    "description": "One of four battalion-patterns-guide.md example bodies Phase 35 plan 35-09 flagged as carrying pre-existing API-shape drift (D-07 fallback): the body at line 134 fails the D-00e throwaway scratch-compile probe (examples/_scratch.rs + cargo check --example _scratch --features llm-openai) even after the OpenAIAdapter casing fix -- missing Arc/OpenAIAdapter imports, an un-awaited async .build(), and further per-body Campaign/Phalanx/ChainOfCommand builder API drift. Probed, not rewritten, per D-07 scope. Recorded in .planning/phases/36.1-deferred-items-closure/36.1-evidence/36.1-04-scratch-probe.txt.",
    "status": "waived",
    "reason": "appendix sample fenced `rust,ignore`, does not compile against the shipped API (see 36.1-04 probe); Owner: v0.11.0 docs-currency pass. Re-check: that milestone's discuss step.",
    "recorded_at": "2026-09-18T05:30:54.314Z",
    "resolved_at": "2026-09-18T05:30:54.536Z"
  },
  {
    "id": 54,
    "kind": "unmet-truth",
    "phase": "35",
    "file": "docs/src/appendix/battalion-patterns-guide.md",
    "line": 232,
    "description": "One of four battalion-patterns-guide.md example bodies Phase 35 plan 35-09 flagged as carrying pre-existing API-shape drift (D-07 fallback): the body at line 232 fails the D-00e throwaway scratch-compile probe (examples/_scratch.rs + cargo check --example _scratch --features llm-openai) even after the OpenAIAdapter casing fix -- missing Arc/OpenAIAdapter imports, an un-awaited async .build(), and further per-body Campaign/Phalanx/ChainOfCommand builder API drift. Probed, not rewritten, per D-07 scope. Recorded in .planning/phases/36.1-deferred-items-closure/36.1-evidence/36.1-04-scratch-probe.txt.",
    "status": "waived",
    "reason": "appendix sample fenced `rust,ignore`, does not compile against the shipped API (see 36.1-04 probe); Owner: v0.11.0 docs-currency pass. Re-check: that milestone's discuss step.",
    "recorded_at": "2026-09-18T05:30:54.731Z",
    "resolved_at": "2026-09-18T05:30:54.994Z"
  },
  {
    "id": 55,
    "kind": "unmet-truth",
    "phase": "35",
    "file": "docs/src/appendix/battalion-patterns-guide.md",
    "line": 354,
    "description": "One of four battalion-patterns-guide.md example bodies Phase 35 plan 35-09 flagged as carrying pre-existing API-shape drift (D-07 fallback): the body at line 354 fails the D-00e throwaway scratch-compile probe (examples/_scratch.rs + cargo check --example _scratch --features llm-openai) even after the OpenAIAdapter casing fix -- missing Arc/OpenAIAdapter imports, an un-awaited async .build(), and further per-body Campaign/Phalanx/ChainOfCommand builder API drift. Probed, not rewritten, per D-07 scope. Recorded in .planning/phases/36.1-deferred-items-closure/36.1-evidence/36.1-04-scratch-probe.txt.",
    "status": "waived",
    "reason": "appendix sample fenced `rust,ignore`, does not compile against the shipped API (see 36.1-04 probe); Owner: v0.11.0 docs-currency pass. Re-check: that milestone's discuss step.",
    "recorded_at": "2026-09-18T05:30:55.190Z",
    "resolved_at": "2026-09-18T05:30:55.444Z"
  },
  {
    "id": 56,
    "kind": "lint-warning",
    "phase": "38",
    "file": "crates/paladin-core/src/platform/container/cost.rs",
    "line": null,
    "description": "Pre-existing rustdoc broken_intra_doc_links (Cost/CurrencyCode/PriceRow unresolved in module doc comment); introduced by plan 38-02, out of scope for 38-04, logged to phase deferred-items.md",
    "status": "fixed",
    "reason": "Closed by Phase 57 (57-11, D-05): cargo doc -p paladin-ai-core --no-deps prints 0 warning lines and cargo doc --workspace --all-features --no-deps with RUSTDOCFLAGS set to -D warnings exits 0 on 7ab20afba (first measured in 55-CORRECTNESS-EVIDENCE.md); see 57-REGISTER-EVIDENCE.md",
    "recorded_at": "2026-09-26T02:43:14.297Z",
    "resolved_at": "2026-11-04T22:11:52.312Z"
  },
  {
    "id": 57,
    "kind": "deviation",
    "phase": "40",
    "file": "docs/src/deployment-topologies/http-service-host.md",
    "line": null,
    "description": "40-03: plan Task 2 negated grep '^\\s*api_keys\\s*:' over src/application/cli is a false positive on a Rust parameter (env.rs:22); intent verified by refined grep, not fixed",
    "status": "waived",
    "reason": "Plan-text issue, not a code defect: 40-03's negated acceptance grep '^\\s*api_keys\\s*:' over src/application/cli matched a Rust parameter 'api_keys: &HashMap<K, String>' in src/application/cli/templates/env.rs; the intent (the onboarding template emits no tenantless api_keys YAML key) was verified by a refined grep in 40-03 and the template needed no change. Waived in 40-06 as directed by the phase orchestrator.",
    "recorded_at": "2026-09-29T00:00:16.256Z",
    "resolved_at": "2026-09-29T11:49:59.820Z"
  },
  {
    "id": 58,
    "kind": "deviation",
    "phase": "40",
    "file": "crates/paladin-web/src/thread_controller.rs",
    "line": null,
    "description": "(Phase 40 D-14 deferral, T-40-23) The /v1/threads routes -- GET /threads (lists every thread), GET /threads/{id}, GET /threads/{id}/state, GET /threads/{id}/history, POST /threads/{id}/resume, POST /threads/{id}/fork, DELETE /threads/{id} -- are not tenant-scoped because threads carry no tenant, so an authenticated principal can enumerate another tenant's threads and read their Waypoint state and history although that tenant's /runs routes answer 404. Closing condition: record a tenant on the thread (or derive it from the thread's runs) and route every /threads/{id}* handler through one shared visibility gate like run_controller::load_visible_run. Owner: Phase 41 planning if allowance enforcement needs thread ownership, else a v0.11 hygiene phase.",
    "status": "fixed",
    "reason": "Closed by Phase 53 (plans 53-03 and 53-04, ADR-0063): every /v1/threads/{id} route enters load_visible_thread and a thread belongs to the tenant of its latest run; evidence thread_controller::tests::every_thread_id_route_hides_foreign_threads_behind_the_missing_thread_404 and the list_threads_ tests (53-TENANT-EVIDENCE.md).",
    "recorded_at": "2026-09-29T11:49:59.678Z",
    "resolved_at": "2026-10-31T14:18:13.197Z"
  },
  {
    "id": 59,
    "kind": "deviation",
    "phase": "40",
    "file": ".project/current-exports.txt",
    "line": null,
    "description": "(40-06 Task 2) The plan's acceptance grep for RunReadScope/TenantId in .project/current-exports.txt cannot pass by the tool's design: cargo-public-api lists a re-exported foreign-crate module as one 'pub use paladin::core::platform::container::principal' line (exactly as the existing cost and treasury_ledger lines), never its items. The refreshed baseline does carry every facade-visible Phase 40 item (execute_scoped, execute_stream_scoped, ApiKeyConfig.tenant, BearerTokenAuthConfig.tenant, AuthConfig::validate, the principal re-export, cancel's Option<principal::PrincipalRef>) and make api-surface exits 0. Plan-text issue, not a code defect; left open for the operator to waive.",
    "status": "waived",
    "reason": "Tool-design limitation, not a defect: cargo-public-api lists the re-exported principal module as a single pub-use line, so item-level names cannot appear in current-exports.txt. Every facade-visible Phase 40 item is present in the baseline (execute_scoped, execute_stream_scoped, ApiKeyConfig.tenant, AuthConfig::validate, principal re-export); the 40-06 SUMMARY records the measured evidence.",
    "recorded_at": "2026-09-29T11:49:59.952Z",
    "resolved_at": "2026-09-29T12:16:51.627Z"
  },
  {
    "id": 60,
    "kind": "deviation",
    "phase": "45",
    "file": "src/application/services/run/worker.rs",
    "line": null,
    "description": "Closing condition of row 31 (WR-02) is met: run_agent's success and failure return paths now bind the live event bus, emit through map_trace_event (RunStarted/NodeStarted/NodeFinished/RunFinished via a per-run TraceDispatcher) and enqueue webhook deliveries via webhook_delivery_for_outcome; the pinning test is inverted to agent_kind_run_with_a_webhook_enqueues_a_delivery, with agent_kind_run_streams_done_live and agent_kind_run_emits_exactly_one_terminal_event as sibling evidence. Row 31 itself stays waived (only open->fixed|waived transitions exist). Phase 45 plan 45-02 (PLAT-08).",
    "status": "fixed",
    "reason": "",
    "recorded_at": "2026-09-29T22:37:02.721Z",
    "resolved_at": "2026-09-29T22:37:06.572Z"
  },
  {
    "id": 61,
    "kind": "deviation",
    "phase": "45",
    "file": ".planning/phases/45-rustfs-swap-platform-observability-deviations/45-BENCH-EVIDENCE.md",
    "line": null,
    "description": "Amends row 35 (Phase 28 tracing-overhead deviation): OBS-05 re-measure at Phase 45 point C, paladin::trace target enabled, after the D-17 fixes (enablement guard, per-thread buffer reuse, CompositeSink last-child move) did NOT meet the <=3% bar: log_sink +19.36%, composite +16.19% against a 120.00us untraced baseline (maintainer's machine, 2026-09-30, 45-BENCH-EVIDENCE.md; Verdict: AMEND). Serialisation-skipped _target_off rows still cost +16.24%/+18.57%, so the remaining cost is not serialisation. Amended closing condition: accepted-pending at +19.36%/+16.19% after the D-17 fixes, 2026-09-30, 45-BENCH-EVIDENCE.md; the maintainer accepts this figure at Phase 45 UAT, then gsd-tools windows waive <id> with the acceptance text. The I/O-bound re-scope stays deferred (no I/O-bound bench added in Phase 45, D-19). Row 35 itself stays waived.",
    "status": "waived",
    "reason": "Maintainer accepted at Phase 45 UAT (test 4, 2026-09-30): +19.36% (log_sink) / +16.19% (composite) tracing overhead at point C recorded as the new figure in place of the <=3% PRD 07 bar; remaining cost sits in the dispatcher/sink path, not serialisation; I/O-bound re-scope stays deferred per D-19.",
    "recorded_at": "2026-09-30T16:44:57.003Z",
    "resolved_at": "2026-09-30T19:52:30.554Z"
  },
  {
    "id": 62,
    "kind": "deviation",
    "phase": "41",
    "file": "config.example.yml",
    "line": null,
    "description": "The config loader performs no ${VAR} expansion (pinned by src/config/treasurer.rs::yaml_env_placeholder_is_not_expanded; no expansion code exists under src/ or crates/), so the http.auth.api_keys[].key: \"${PALADIN_API_KEY_CI}\" examples in config.example.yml (lines 161, 165) and k8s/server/configmap.yaml (lines 36, 40; its header also claims the server expands them at load time) would load the literal placeholder as the key value unless the deployment substitutes it before the file is read. Closing condition: document the substitution step or replace the examples with env-override guidance. Owner: Phase 46 docs currency.",
    "status": "fixed",
    "reason": "Closed by Phase 54 (plans 54-01, 54-02, 54-06; FIRST-01): a key containing ${ is refused at config load naming the entry (validate_refuses_an_unexpanded_placeholder_key; boot path build_auth_config_refuses_an_unexpanded_placeholder_key); config.example.yml ships api_keys: [] with commented key: \"\" entries (shipped_example_* tests); the k8s/server config is a Secret with key: \"\" entries and configmap.yaml is retired; Docker and compose mount a literal-key config. No expansion path was added. Evidence: 54-FIRST-EVIDENCE.md.",
    "recorded_at": "2026-10-03T22:52:46.178Z",
    "resolved_at": "2026-11-01T01:19:43.391Z"
  },
  {
    "id": 63,
    "kind": "deviation",
    "phase": "41",
    "file": "crates/paladin-storage/migrations/sqlite/010_add_run_schedule_created_by.sql",
    "line": null,
    "description": "Schedules created before Phase 41 have a NULL created_by (run_schedules.tenant_id and api_key_id both NULL) and keep firing unattributed and ungated by any allowance (D-08). Closing condition: an operator re-creates them through POST /v1/schedules so the creator is stamped; a backfill and PATCH re-assignment of created_by are deferred ideas in 41-CONTEXT.",
    "status": "fixed",
    "reason": "Closed by Phase 53 (plan 53-06, TENANT-10, MIGRATION 11.8): boot now logs one warn naming every schedule with no recorded creator, proven by run_api_wiring::tests::schedule_scan_reports_every_unattributed_schedule_ascending_in_one_line; operators re-create them via POST /v1/schedules, no backfill is claimed.",
    "recorded_at": "2026-10-03T23:46:40.147Z",
    "resolved_at": "2026-10-31T14:18:13.284Z"
  },
  {
    "id": 64,
    "kind": "deviation",
    "phase": "42",
    "file": "src/application/services/run/worker.rs",
    "line": null,
    "description": "D-08: worker-dispatched Runnable::Agent runs write no Waypoint, so a Treasurer-halted agent-kind run cannot be forked from a checkpoint; it is resumed by a fresh POST /v1/runs that re-executes from the start, and the HTTP agent routes have no run row at all. ALLOW-03 continue-from-checkpoint is met on the engine path and not applicable by construction on the agent loop.",
    "status": "waived",
    "reason": "Re-homed: owner=Treasurer maintainers (next feature milestone roadmap), revisit=when worker-dispatched agent-kind runs gain a Waypoint or ALLOW-03 is re-scoped for the agent loop, basis=ADR-0057 D-08 (agent-loop no-Waypoint contract) and v0.11.1 inventory section H. Accepted contract under Phase 57 D-03 and D-00e: a halted agent-kind run resumes by a fresh POST /v1/runs.",
    "recorded_at": "2026-10-07T00:52:04.918Z",
    "resolved_at": "2026-11-04T22:34:11.831Z"
  },
  {
    "id": 65,
    "kind": "deviation",
    "phase": "42",
    "file": "src/application/services/treasurer/guard.rs",
    "line": null,
    "description": "D-01 (ADR-0057): the mid-run boundary check is a check-only balance read with no reservation, so runs admitted in the same instant can all start and each one halts at its first boundary after the allowance is exhausted; overshoot is bounded to one superstep's spend per run (not per principal). Owner: the Treasurer maintainers; rationale: a reservation hold per superstep would need an estimate rule ADR-0057 records as missing, so the race is accepted and bounded rather than prevented. Closing condition: the deferred per-superstep reservation hold ships, or an operator sizes each ceiling with headroom for concurrent runs times one superstep.",
    "status": "waived",
    "reason": "Re-homed: owner=Treasurer maintainers (next feature milestone roadmap), revisit=a per-superstep reservation hold with an estimate rule is designed, basis=ADR-0057 D-01 (check-only mid-run boundary) and v0.11.1 inventory section H. Accepted contract under Phase 57 D-03 and D-00e: overshoot stays bounded to one superstep of spend per run.",
    "recorded_at": "2026-10-07T02:02:07.590Z",
    "resolved_at": "2026-11-04T22:34:12.091Z"
  },
  {
    "id": 66,
    "kind": "deviation",
    "phase": "42",
    "file": "src/application/services/paladin/paladin_execution_service.rs",
    "line": null,
    "description": "G2 (ADR-0057 group e, D-12, 42-01 option-b gate): a true streamed execute/stream call is one provider call with no after_model, so the derived budget cannot cut it mid-flight; admission (including the model_unpriced and zero-budget refusals) is its only gate and its overshoot is that one streamed call. Under the recorded option-b its terminal done carries an informational halt_reason when the terminal usage crossed the derived figure (a crossing report, not a halt: the call had already finished; implemented in 42-08), and is otherwise unchanged, so the done is NOT byte-identical in all cases; D-12's 'the agent stream's terminal done carries the same object' holds for the buffered fallback always and for a true stream when its terminal usage crossed the figure. Owner: the Treasurer maintainers; closing condition: mid-stream usage accounting that can cut a single streamed call.",
    "status": "waived",
    "reason": "Re-homed: owner=Treasurer maintainers (next feature milestone roadmap), revisit=a provider streaming path reports usage mid-stream or ADR-0057 group e is reopened, basis=ADR-0057 group e (G2, D-12, 42-01 option-b) and v0.11.1 inventory section H. Accepted contract under Phase 57 D-03 and D-00e: the overshoot of a true streamed call is that one call.",
    "recorded_at": "2026-10-07T02:02:07.736Z",
    "resolved_at": "2026-11-04T22:34:12.187Z"
  },
  {
    "id": 67,
    "kind": "deviation",
    "phase": "42",
    "file": "crates/paladin-battalion/src/engine/settlement.rs",
    "line": null,
    "description": "G15: a graph Paladin node on a model with no treasurer.pricing row settles nothing (an unpriced call has no cost and nothing is fabricated, D-00c), so the superstep-boundary check cannot see that node's spend and an allowance cannot bound it; workflow assistants are not refused at admission for an unpriced model (only agent routes and agent-kind runs are, 422 model_unpriced). Owner: the operator; rationale: pricing is operator-supplied configuration and the engine has no source for a price it was not given. Operators must price every model a metered principal can reach; closing condition: a pricing-coverage check at graph registration, deferred.",
    "status": "fixed",
    "reason": "Fixed by Phase 67 (plans 67-02, 67-06, 67-14), superseding the Phase 55 waiver: workflow node models are checked at admission, create/publish and boot when the Treasurer is active and reported otherwise",
    "recorded_at": "2026-10-07T02:02:08.278Z",
    "resolved_at": "2026-12-14T14:01:32.752Z"
  },
  {
    "id": 68,
    "kind": "unrun-verify",
    "phase": "48",
    "file": "Makefile",
    "line": null,
    "description": "48-09: make security (cargo-audit, cargo-deny) not run locally, tools absent; CI Security Audit and License & Dependency Policy jobs are red on the branch before and after Phase 48 with Cargo.lock unchanged",
    "status": "fixed",
    "reason": "Closed by Phase 57 (57-01, 57-11, D-05): make security exits 0 on 4b115d511 after the RUSTSEC-2026-0429 row (both legs, advisories ok, bans ok, licenses ok, sources ok); CI Security Audit job 126917997616 and License & Dependency Policy job 126917997392 succeeded in run 41927940508 on 4b115d511; see 57-REGISTER-EVIDENCE.md",
    "recorded_at": "2026-10-14T00:14:54.346Z",
    "resolved_at": "2026-11-04T23:19:40.919Z"
  },
  {
    "id": 69,
    "kind": "unrun-verify",
    "phase": "48",
    "file": "scripts/coverage.sh",
    "line": null,
    "description": "48-09: workspace coverage percentage not measured locally (no Docker daemon, no object store, 3 GB free); CI Coverage job passed the 82 percent gate on dcbcb63 but its figure was not retrievable (artifact download denied)",
    "status": "fixed",
    "reason": "Closed by Phase 57 (57-11, D-05): CI Coverage job 126153522434 succeeded in run 41703614636 on d9a48cfc6 (after the 48-09 cause) and passed the 82 percent gate with 92.74 percent measured on 70657919 (47-CI-EVIDENCE.md) and 92.79 percent locally in Phase 56 (DOGF-05); pushed head 4b115d511: Coverage job 126917997573 succeeded in run 41927940508 and measured 92.86 percent (172187 of 185431 lines); see 57-REGISTER-EVIDENCE.md",
    "recorded_at": "2026-10-14T00:14:54.479Z",
    "resolved_at": "2026-11-04T22:38:20.907Z"
  },
  {
    "id": 70,
    "kind": "unrun-verify",
    "phase": "50",
    "file": "Cargo.toml",
    "line": null,
    "description": "50-01: full 'cargo test --workspace' not run to completion: the workspace test build exhausted the sandbox disk quota (No space left on device while linking); targeted verifies all passed instead (provider_swap_matrix --features llm-all, paladin-llm --all-features --lib 651 tests, cargo clippy --all-targets --features llm-all -D warnings, cargo fmt --check, make check-consumer-surface, make api-surface)",
    "status": "fixed",
    "reason": "",
    "recorded_at": "2026-10-15T14:44:02.279Z",
    "resolved_at": "2026-10-16T21:57:01.717Z"
  },
  {
    "id": 71,
    "kind": "skipped-test",
    "phase": "50",
    "file": "tests/provider_swap_matrix.rs",
    "line": null,
    "description": "50-01: 19 provider_swap_matrix cases are #[ignore = 'red until plan 50-NN'] by design (50-03: 7, 50-05: 3, 50-12: 7, 50-13: 1, 50-14: 1); each fixing plan must un-ignore the cases it names; none may remain ignored at phase close",
    "status": "fixed",
    "reason": "",
    "recorded_at": "2026-10-15T14:44:02.458Z",
    "resolved_at": "2026-10-16T21:57:01.844Z"
  },
  {
    "id": 72,
    "kind": "unrun-verify",
    "phase": "50",
    "file": "Makefile",
    "line": 367,
    "description": "50-02: make clean-code stops at lint-shell (shellcheck not installed in the sandbox); fmt, clippy -D warnings and workspace check passed separately",
    "status": "fixed",
    "reason": "",
    "recorded_at": "2026-10-15T16:23:35.635Z",
    "resolved_at": "2026-10-16T21:57:01.946Z"
  },
  {
    "id": 73,
    "kind": "unrun-verify",
    "phase": "50",
    "file": "src/infrastructure/web/run_api_wiring.rs",
    "line": 2369,
    "description": "Wave 1 post-merge gate (plans 50-02, 50-04): cargo test --workspace --lib --bins passes 1348 tests but build_run_api_persists_no_run_traces_by_default and build_run_api_persists_run_traces_when_trace_persist_is_set fail with 'the run never reached a terminal status' (10 s worker deadline). Reproduced identically at the pre-wave-1 commit 28b6a69b in a throwaway worktree, so it is pre-existing and sandbox-specific, not a Phase 50 regression; CI on the pushed branch is the proof of record.",
    "status": "fixed",
    "reason": "Closed by Phase 55 plan 55-09 (TESTS-01, D-08): build_run_api_persists_run_traces_when_trace_persist_is_set and build_run_api_persists_no_run_traces_by_default inject a scripted PaladinPort through the crate-private build_run_api_with_engine_port seam and pass with every proxy variable and OPENAI_API_KEY unset; see 55-CORRECTNESS-EVIDENCE.md Hermetic and flake proofs.",
    "recorded_at": "2026-10-15T17:13:24.980Z",
    "resolved_at": "2026-11-01T19:15:36.078Z"
  },
  {
    "id": 74,
    "kind": "deviation",
    "phase": "50",
    "file": "crates/paladin-llm/src/compat/engine.rs",
    "line": null,
    "description": "50-12: vendor total_tokens not copied into TokenUsage (D-02 invariant kept; plan truth 'never recomputed' unimplemented); owner decision pending",
    "status": "fixed",
    "reason": "",
    "recorded_at": "2026-10-16T16:30:20.647Z",
    "resolved_at": "2026-10-19T00:23:33.046Z"
  },
  {
    "id": 75,
    "kind": "deviation",
    "phase": "50",
    "file": "crates/paladin-llm/src/openai/adapter.rs",
    "line": null,
    "description": "50-16 closeout: the OpenAI adapter sends max_tokens, which gpt-5.4-nano (the probed default model) rejects with HTTP 400 (it wants max_completion_tokens; 50-SEED-PROBE.md probe 11). The ModelProfile has no field for the token-limit parameter name. Carried unfixed from 50-06, 50-08 and 50-09; documented in the Switching providers page and the CHANGELOG known limitations. Needs an owner decision on the profile field or an adapter fix",
    "status": "fixed",
    "reason": "",
    "recorded_at": "2026-10-16T21:57:02.053Z",
    "resolved_at": "2026-10-17T18:32:44.959Z"
  },
  {
    "id": 76,
    "kind": "deviation",
    "phase": "50",
    "file": "crates/paladin-llm/src/kimi/adapter.rs",
    "line": null,
    "description": "50-16 closeout: the Kimi adapter-wide fallback profile (temperature Fixed(1.0), top_p Fixed(0.95), declared range (1.0, 1.0)) comes from the 2026-08-22 measurement and contradicts the 2026-10-15 probe (kimi-k2.6 and kimi-k3 accept only 0.6 and reject top_p). Applies to unseeded Kimi ids only; carried unreconciled from 50-06 and 50-15; labelled unverified on the Switching providers page. Owner decision pending",
    "status": "fixed",
    "reason": "",
    "recorded_at": "2026-10-16T21:57:02.159Z",
    "resolved_at": "2026-10-17T18:55:35.713Z"
  },
  {
    "id": 77,
    "kind": "deviation",
    "phase": "50",
    "file": "crates/paladin-llm/src/grok/adapter.rs",
    "line": null,
    "description": "G-50-5a remainder (c): Grok's vendor-computed cost_in_usd_ticks and num_sources_used are not parsed or compared with the Treasurer price; owner-accepted deferral, 2026-10-17, kept open; plan 50-22's probe (live_vendor_smoke --usage, 50-USAGE-PROBE.md) recorded the cross-check data; closing condition: parse both fields on the Grok wire and compare cost_in_usd_ticks with the Treasurer price under the ADR-0061 visibility rule, with fixture tests",
    "status": "waived",
    "reason": "Re-homed: owner=DF3NDR, revisit=when the Grok adapter parses cost_in_usd_ticks and num_sources_used and compares them with the Treasurer price, basis=ADR-0061 and milestone decision B9 (cross-check data in 50-USAGE-PROBE.md). Owner-accepted vendor-cost deferral of 2026-10-17, kept under Phase 57 D-03 and D-00e.",
    "recorded_at": "2026-10-19T00:23:33.273Z",
    "resolved_at": "2026-11-04T22:34:12.371Z"
  },
  {
    "id": 78,
    "kind": "deviation",
    "phase": "50",
    "file": "crates/paladin-ports/src/output/spend_scope.rs",
    "line": null,
    "description": "50-REVIEW WR-03 (G-50-5a remainder (b)): a hopped-past fallback bill reached ATTEMPT_SPEND only when its whole model call returned, so a Battalion attempt dropped by its deadline or idle bound while a later hop was in flight was not charged for the earlier hop's billed refusal; commit 0cdbc302 documented it as a limit; closing condition: the bill is priced and counted into the attempt scope at its hop, proven by paused-clock drop tests (plan 50-32).",
    "status": "fixed",
    "reason": "",
    "recorded_at": "2026-10-19T13:00:16.400Z",
    "resolved_at": "2026-10-19T15:50:15.480Z"
  },
  {
    "id": 79,
    "kind": "deviation",
    "phase": "50.1",
    "file": ".planning/phases/50.1-consumer-surface-readiness/50.1-SEED-PROBE.md",
    "line": null,
    "description": "50.1-07: probe was run by Claude at operator direction in the devcontainer (plan assumed an operator-machine run); grok-4.7 and 7 default-rejected candidates are not measured end to end and must not be seeded",
    "status": "waived",
    "reason": "Re-homed: owner=DF3NDR, revisit=an operator-machine seed-probe run before the next model-seed change, basis=50.1-SEED-PROBE.md (probe run in the devcontainer at operator direction). grok-4.7 and the 7 default-rejected candidates stay unseeded until measured end to end (Phase 57 D-03, D-00e).",
    "recorded_at": "2026-10-20T16:26:47.433Z",
    "resolved_at": "2026-11-04T22:34:12.491Z"
  },
  {
    "id": 80,
    "kind": "todo",
    "phase": "46",
    "file": "crates/paladin-battalion/src/engine/superstep.rs",
    "line": null,
    "description": "Deferred debt line (ROADMAP tech-debt list): oversized service files. Measured 2026-10-24 with wc -l: engine/superstep.rs 16,018 raw / ~5,363 production (first #[cfg(test)] mod at line 5364); engine/mod.rs 14,324 / ~3,251 (test module from line 3258 plus three cfg(test) import lines); paladin_execution_service.rs 10,858 / ~4,419 (ten cfg(test) modules, first at line 4382). The audit's 2,757 / 2,294 / 1,840 figures were for since-reshaped files.",
    "status": "waived",
    "reason": "Waived at Phase 46 (D-18): decomposition is a multi-phase refactor with no requirement behind it and no consumer-visible effect; deferred as a candidate phase for the next milestone's roadmap. Figures are measured, raw and production-only, so the debt is not overstated.",
    "recorded_at": "2026-10-24T13:47:00.421Z",
    "resolved_at": "2026-10-24T13:47:07.513Z"
  },
  {
    "id": 81,
    "kind": "todo",
    "phase": "46",
    "file": "benches/engine_benchmarks.rs",
    "line": null,
    "description": "Deferred debt line: clone/lock-contention work (383 .clone() calls and nine orchestrator locks at ingest), previously blocked on benchmark evidence.",
    "status": "waived",
    "reason": "Waived at Phase 46 (D-19): the benchmark blocker is gone -- benches/engine_benchmarks.rs (bench_waypoint_save, bench_superstep_cost, bench_superstep_cost_sink_variants) and benches/config_benchmarks.rs exist and run. No benchmark attributes a regression to cloning or lock wait; this is not proof that no contention exists. The one standing overhead, the accepted tracing cost in WINDOWS rows 35/61 (+19.36% log_sink / +16.19% composite against a 120.00us untraced baseline, row 61), sits in the dispatcher/sink path, the first place a clone, channel or lock cost would show and the first place to look. Re-open when a bench regression is attributed to cloning or lock wait.",
    "recorded_at": "2026-10-24T13:47:11.673Z",
    "resolved_at": "2026-10-24T13:47:17.245Z"
  },
  {
    "id": 82,
    "kind": "deviation",
    "phase": "46",
    "file": ".planning/decisions/0015-core-ports-dependency-allowlist.md",
    "line": null,
    "description": "Deferred debt line: paladin-core / paladin-ports dependency allowlists (declared 6 / 7, shipping 14 / 10 at ingest). Fixed: ADR-0015 rebaselined to the measured sets with the purity invariant; Phase 46 (D-20/D-21) re-measured 14 / 12 (log added to paladin-ports, ADR-0015 amendment 2026-10-24) and pinned them with scripts/check-dependency-allowlist.sh in make check-gates and CI's cargo-deny job.",
    "status": "fixed",
    "reason": "",
    "recorded_at": "2026-10-24T13:47:17.331Z",
    "resolved_at": "2026-10-24T13:47:20.422Z"
  },
  {
    "id": 83,
    "kind": "unrun-verify",
    "phase": "52",
    "file": ".github/workflows/ci.yml",
    "line": null,
    "description": "actionlint not runnable in sandbox; CI Workflow Lint job gates the 52-01 ci.yml edits (A-52-03)",
    "status": "fixed",
    "reason": "Closed by Phase 57 (57-11, D-05): CI Workflow Lint job 124029754795 succeeded in run 41045889697 on PR 61 merge 84686acfb and job 124670697434 succeeded in main run 41246424413 on 8b23cb4c5, both after the 52-01 ci.yml edits (be5867729, bd1665e4b); pushed head 4b115d511: Workflow Lint job 126917997309 succeeded in run 41927940508; see 57-REGISTER-EVIDENCE.md",
    "recorded_at": "2026-10-28T19:29:42.085Z",
    "resolved_at": "2026-11-04T22:38:21.015Z"
  },
  {
    "id": 84,
    "kind": "unrun-verify",
    "phase": "52",
    "file": ".github/workflows/ci.yml",
    "line": null,
    "description": "actionlint not installed in sandbox; 52-06 ci.yml edits (labeled type, e2e/publish-dry-run conditions) await CI Workflow Lint job",
    "status": "fixed",
    "reason": "Closed by Phase 57 (57-11, D-05): CI Workflow Lint job 124670697434 succeeded in main run 41246424413 on 8b23cb4c5 and job 126363067412 succeeded in branch run 41765477891 on 69de7c285, both containing the 52-06 ci.yml edits (2644b974c); pushed head 4b115d511: Workflow Lint job 126917997309 succeeded in run 41927940508; see 57-REGISTER-EVIDENCE.md",
    "recorded_at": "2026-10-29T01:38:56.452Z",
    "resolved_at": "2026-11-04T22:38:21.123Z"
  },
  {
    "id": 85,
    "kind": "deviation",
    "phase": "53",
    "file": "crates/paladin-web/src/thread_controller.rs",
    "line": 815,
    "description": "53-REVIEW WR-01, owner-accepted follow-up (53-UAT test 2): a run row with UnknownSchemaVersion on any tenant's thread falls into the Err(other) arm of visible_thread_page and aborts the walk, so every non-admin GET /v1/threads returns 500 until the row is repaired (likely after a downgrade). Fix: skip-and-log UnknownSchemaVersion in the list walk like Serialization; consider making it hideable in run_repo_error_for_scope. Proposed owner: Phase 55 (correctness fixes).",
    "status": "fixed",
    "reason": "Closed by Phase 57 (57-03, 57-04, D-02): on d0b0022ec thread_controller::tests::list_threads_skips_a_newer_schema_thread_for_a_tenant and newer_schema_owner_row_hides_the_thread_from_a_tenant ok (cargo test -p paladin-web --lib thread_controller::, 56 passed); owner rule recorded in ADR-0063 and MIGRATION by 57-04; see 57-REGISTER-EVIDENCE.md",
    "recorded_at": "2026-10-31T17:57:36.525Z",
    "resolved_at": "2026-11-04T22:38:21.236Z"
  },
  {
    "id": 86,
    "kind": "deviation",
    "phase": "53",
    "file": "crates/paladin-web/src/thread_controller.rs",
    "line": 739,
    "description": "53-REVIEW WR-02, owner-accepted follow-up (53-UAT test 2): the latest-run lookup uses list(limit: 1), and the SQLite/Postgres list decodes limit+1 rows, so one corrupt OLDER run row returns Serialization and locks tenant A out of its own thread (404 on every gated route, 500 for Admin and on submit/fork via ensure_thread_visible in submission.rs:289). Fix: a port method that reads exactly the newest run (LIMIT 1), used in both places. Proposed owner: Phase 55 (correctness fixes).",
    "status": "fixed",
    "reason": "Closed by Phase 57 (57-02, 57-03, D-02): on d0b0022ec owner_run_for_thread_decodes_only_the_owner_row ok on the in-memory and SQLite legs, the PostgreSQL owner-query shape guard ok, and http_surface_tests::thread_owner_is_the_earliest_attributed_run_over_sqlite ok; see 57-REGISTER-EVIDENCE.md",
    "recorded_at": "2026-10-31T17:57:36.623Z",
    "resolved_at": "2026-11-04T22:38:21.352Z"
  },
  {
    "id": 87,
    "kind": "deviation",
    "phase": "53",
    "file": "crates/paladin-core/src/platform/container/principal.rs",
    "line": 325,
    "description": "53-REVIEW WR-03, owner-accepted follow-up (53-UAT test 2): thread ownership is the latest run's submitted_by, so an Admin fork/submit onto tenant A's thread, or an unattributed (schedule-fired, submitted_by None) run, transfers or hides the thread and tenant A gets 404 on a thread it created. Matches SPEC AC-04 as written. Fix: derive ownership from the first or earliest attributed run, or keep the original tenant's attribution on admin forks; at minimum document the transfer in ADR-0063 and parley-and-chronicle.md. Proposed owner: Phase 55 (correctness fixes).",
    "status": "fixed",
    "reason": "Closed by Phase 57 (57-02, 57-03, D-02): on d0b0022ec owner_run_for_thread_ignores_later_admin_and_unattributed_runs and owner_run_for_thread_returns_the_earliest_attributed_run ok on the in-memory and SQLite legs, thread_controller admin_run_on_a_tenant_thread_does_not_move_its_owner and unattributed_run_on_a_tenant_thread_does_not_move_its_owner ok, and submission::tests::submit_guard_reads_the_owner_run_not_the_newest_run ok; see 57-REGISTER-EVIDENCE.md",
    "recorded_at": "2026-10-31T17:57:36.724Z",
    "resolved_at": "2026-11-04T22:38:21.456Z"
  },
  {
    "id": 88,
    "kind": "deviation",
    "phase": "45",
    "file": "src/application/services/run/worker.rs",
    "line": 1995,
    "description": "45-REVIEW WR-05 (found live by the Phase 57 sweep, D-14): persist_failure stores the agent/engine failure text verbatim on the run row and the failed-persist warn! logs it, so a provider response body or key embedded in an error reaches GET /v1/runs/{id} and the log; worker_tests pinned the raw marker as readable. Fix: redact then bound (plan 57-05).",
    "status": "fixed",
    "reason": "Closed by Phase 57 (57-05, D-14): on d0b0022ec worker_tests::bounded_run_error_redacts_before_bounding and agent_kind_run_emits_exactly_one_terminal_event ok (cargo test --lib --features web-server, fix commit 43d740c34); see 57-REGISTER-EVIDENCE.md",
    "recorded_at": "2026-11-04T14:12:20.397Z",
    "resolved_at": "2026-11-04T22:38:21.559Z"
  },
  {
    "id": 89,
    "kind": "deviation",
    "phase": "41",
    "file": "src/infrastructure/web/run_api_wiring.rs",
    "line": 1352,
    "description": "41-REVIEW WR-05 (found live by the Phase 57 sweep, D-14): an operator webhook configured without a secret (or with APP_TREASURER_ALLOWANCE_WEBHOOK_SECRET=\"\") is signed with the empty key, so X-Paladin-Signature authenticates nothing, and boot gives no signal. Fix: empty is absent plus one boot warning (plan 57-05).",
    "status": "fixed",
    "reason": "Closed by Phase 57 (57-05, D-14): on d0b0022ec config::treasurer::tests::empty_env_operator_webhook_secret_is_treated_as_absent and run_api_wiring::tests::operator_webhook_secret_warning_line_names_the_key_and_never_the_url and operator_webhook_secret_warning_line_is_silent_with_a_secret ok (fix commit d26c871d8); see 57-REGISTER-EVIDENCE.md",
    "recorded_at": "2026-11-04T14:19:23.050Z",
    "resolved_at": "2026-11-04T22:38:21.665Z"
  },
  {
    "id": 90,
    "kind": "deviation",
    "phase": "45",
    "file": "crates/paladin-storage/src/minio.rs",
    "line": 551,
    "description": "45-REVIEW CR-01 (found live by the Phase 57 sweep, D-14): list_files passes ListOptions.limit to rust-s3 Bucket::list as the delimiter, so the limit is ignored and every key containing the limit's digits is rolled into CommonPrefixes and dropped; health_check repeats it. Fix: list_page with max_keys plus continuation (plan 57-06).",
    "status": "fixed",
    "reason": "Closed by Phase 57 (57-06, 57-11, D-14): minio::tests::list_request_sends_the_limit_as_max_keys_never_as_a_delimiter ok on d0b0022ec (fix commit b5ba82365); CI Integration Tests job 126917997844 in run 41927940508 on 4b115d511 ran test_list_files_honours_limit_and_drops_no_keys ok against RustFS; see 57-REGISTER-EVIDENCE.md",
    "recorded_at": "2026-11-04T16:13:05.569Z",
    "resolved_at": "2026-11-04T23:19:41.120Z"
  },
  {
    "id": 91,
    "kind": "deviation",
    "phase": "45",
    "file": "crates/paladin-storage/src/minio.rs",
    "line": 999,
    "description": "45-REVIEW WR-02 (found live by the Phase 57 sweep, D-14): every non-2xx S3 response reaches callers as HttpFailWithBody and the map_err closures format it with Display, embedding the raw body (access-key id, request detail) in FileStorageError text. Fix: one s3_err_summary helper (plan 57-06).",
    "status": "fixed",
    "reason": "Closed by Phase 57 (57-06, D-14): on d0b0022ec minio::tests::s3_err_summary_never_echoes_the_response_body and retry_exhaustion_text_never_echoes_the_response_body ok (cargo test -p paladin-storage --features s3 --lib, fix commit 6d0de8905); see 57-REGISTER-EVIDENCE.md",
    "recorded_at": "2026-11-04T16:16:35.635Z",
    "resolved_at": "2026-11-04T22:38:21.770Z"
  },
  {
    "id": 92,
    "kind": "deviation",
    "phase": "45",
    "file": "crates/paladin-storage/src/minio.rs",
    "line": 1008,
    "description": "45-REVIEW WR-01 (found live by the Phase 57 sweep, D-14): upload_part / complete_multipart_upload / abort_multipart_upload rustdoc claims rust-s3 auto-aborts a rejected part; with fail-on-err that branch is unreachable, so callers who trust the doc leak open multipart uploads. Fix: correct the docs (plan 57-06).",
    "status": "fixed",
    "reason": "Closed by Phase 57 (57-06, D-14): doc-only fix 6d0de8905, the rustdoc on upload_part, complete_multipart_upload and abort_multipart_upload says a rejected part leaves the upload open and the caller must abort (read on d0b0022ec), and RUSTDOCFLAGS set to -D warnings cargo doc --workspace --all-features --no-deps exits 0 on 7ab20afba with no code change since; see 57-REGISTER-EVIDENCE.md",
    "recorded_at": "2026-11-04T16:16:35.722Z",
    "resolved_at": "2026-11-04T22:38:21.875Z"
  },
  {
    "id": 93,
    "kind": "deviation",
    "phase": "45",
    "file": "tests/integration/file_storage_integration_tests.rs",
    "line": 407,
    "description": "45-REVIEW WR-03 (found live by the Phase 57 sweep, D-14): the presigned-URL test converts reqwest::Error with ? and its Display includes the full signed URL (X-Amz-Credential, X-Amz-Signature), so a connection failure prints a live presigned URL into CI logs. Fix: map every reqwest error with without_url (plan 57-06).",
    "status": "fixed",
    "reason": "Closed by Phase 57 (57-06, 57-11, D-14): the integration target compiles with --features integration-tests,s3-storage on d0b0022ec (fix commit ac7841931, five without_url sites); CI Integration Tests job 126917997844 in run 41927940508 on 4b115d511 ran test_presigned_urls ok; see 57-REGISTER-EVIDENCE.md",
    "recorded_at": "2026-11-04T16:19:09.532Z",
    "resolved_at": "2026-11-04T23:19:41.268Z"
  },
  {
    "id": 94,
    "kind": "deviation",
    "phase": "51",
    "file": "src/application/services/paladin/paladin_builder.rs",
    "line": 1202,
    "description": "51-REVIEW WR-01 (found live by the Phase 57 sweep, D-14): effort_refusal renders the whole LlmError into a ConfigurationError, so a check_reasoning error carrying vendor text (ProcessingError, ProviderError message), forwarded unchanged by FallbackLlmAdapter, reaches the caller unredacted. Fix: a fixed per-variant label, no payload (plan 57-12).",
    "status": "fixed",
    "reason": "Closed by Phase 57 (57-12, D-14): on d0b0022ec effort_refusal_renders_only_the_error_kind_for_a_failed_check and effort_refusal_through_a_fallback_chain_renders_only_the_error_kind and effort_refusal_for_an_unsupported_parameter_names_model_provider_value_and_reason ok (cargo test --lib --features web-server effort_refusal_, fix commit f55ff310e); see 57-REGISTER-EVIDENCE.md",
    "recorded_at": "2026-11-04T18:38:31.139Z",
    "resolved_at": "2026-11-04T22:38:21.980Z"
  },
  {
    "id": 95,
    "kind": "deviation",
    "phase": "45",
    "file": "src/application/services/run/worker.rs",
    "line": 1793,
    "description": "45-REVIEW WR-04 (found live by the Phase 57 sweep, D-14): run_agent emits the terminal RunFinished (Completed at :1793, Failed at :1844) before update_status/record_outcome/ack and before persist_failure, whose repository-error branch nacks, so subscribers, the herald and the trace see done or error for a run whose row stays running and is redelivered. Fix: emit only after the durable write and ack, on every exit (plan 57-13).",
    "status": "fixed",
    "reason": "Closed by Phase 57 (57-13, D-14): on d0b0022ec the five worker_tests cases agent_completion_whose_status_write_fails and outcome_write_fails and ack_fails and agent_failure_whose_persist_fails and agent_budget::agent_kind_halt_whose_outcome_write_fails emit no terminal event ok (cargo test --lib --features web-server _emits_no_terminal_event, fix commit 2d15a0bdd); see 57-REGISTER-EVIDENCE.md",
    "recorded_at": "2026-11-04T18:59:44.917Z",
    "resolved_at": "2026-11-04T22:38:22.087Z"
  },
  {
    "id": 96,
    "kind": "deviation",
    "phase": "45",
    "file": "src/application/services/run/worker.rs",
    "line": 1838,
    "description": "45-REVIEW WR-06 (found live by the Phase 57 sweep, D-14): the run_agent Err arm emits NodeFinished with TokenUsage::default() and cost None, so a failed agent run reports zero usage and no cost to RunFinished, the herald and the persisted trace although its loop billed calls before failing. Fix: read the run's ATTEMPT_SPEND scope on the Err arm (plan 57-13).",
    "status": "fixed",
    "reason": "Closed by Phase 57 (57-13, D-14): on d0b0022ec worker_tests::failed_agent_run_reports_the_spend_it_incurred_before_failing and failed_agent_run_with_no_billed_call_reports_zero_spend ok, plus agent_loop_cost_tests::non_llm_failure_after_billed_calls_reports_their_spend ok (fix commit 25536a97c); see 57-REGISTER-EVIDENCE.md",
    "recorded_at": "2026-11-04T19:04:46.983Z",
    "resolved_at": "2026-11-04T22:38:22.195Z"
  },
  {
    "id": 97,
    "kind": "deviation",
    "phase": "41",
    "file": "src/application/services/treasurer/mod.rs",
    "line": 251,
    "description": "41-REVIEW WR-01 (found live by the Phase 57 sweep, D-14): a won once-per-window operator allowance notice is lost with no recovery when enqueue_operator_delivery fails (logged and swallowed, the notice row is not given back) or when the submission or confirm future is dropped before confirm or abandon completes. Fix: give back on enqueue failure, cancellation-safe confirm and abandon, a submission drop guard (plan 57-14).",
    "status": "fixed",
    "reason": "Closed by Phase 57 (57-14, D-14): on d0b0022ec treasurer::tests::enqueue_failure_gives_the_notice_back_so_the_next_admission_wins_it and confirm_completes_when_its_caller_is_dropped_mid_enqueue ok and submission::tests::a_submission_dropped_before_its_row_is_written_gives_the_notice_back and a_submission_dropped_after_its_row_is_written_confirms_the_notice ok (fix commits e4563971a and 78951d7ec); see 57-REGISTER-EVIDENCE.md",
    "recorded_at": "2026-11-04T19:43:48.535Z",
    "resolved_at": "2026-11-04T22:38:22.304Z"
  },
  {
    "id": 98,
    "kind": "deviation",
    "phase": "43",
    "file": "crates/paladin-llm/src/cadence.rs",
    "line": 291,
    "description": "43-REVIEW WR-05 (found live by the Phase 57 sweep, D-14): minimum_delay returns err.retry_after() unfiltered, so Retry-After 0, a past HTTP-date or a zero reset reaches CadencePolicy::delay_for as Some(0) and opens a zero-length gate with the streak incremented; a gateway answering every 429 with Retry-After 0 disables pacing. Fix: a zero provider delay is no provider delay (plan 57-15).",
    "status": "fixed",
    "reason": "Closed by Phase 57 (57-15, D-14): on d0b0022ec cadence::tests::a_zero_retry_after_gates_at_least_the_base_delay and a_past_http_date_retry_after_gates_at_least_the_base_delay and a_zero_reset_gates_at_least_the_base_delay and repeated_zero_delay_429s_escalate_the_streak and a_nonzero_retry_after_below_base_is_still_honoured_exactly ok (cargo test -p paladin-llm --lib cadence::, 35 passed, fix commit 5adfda4d9); see 57-REGISTER-EVIDENCE.md",
    "recorded_at": "2026-11-04T20:34:28.135Z",
    "resolved_at": "2026-11-04T22:38:22.412Z"
  },
  {
    "id": 99,
    "kind": "deviation",
    "phase": "43",
    "file": "crates/paladin-llm/src/cadence.rs",
    "line": 275,
    "description": "43-REVIEW WR-04 (found live by the Phase 57 sweep, D-14): note_failure awaits record_rate_limited inline after the provider's 429, so a caller future dropped in the Redis round trip (outer timeout, run cancel, grace-deadline abort) never records the 429 and the fleet keeps sending into the limit. Fix: record in a spawned task the caller awaits (plan 57-15).",
    "status": "fixed",
    "reason": "Closed by Phase 57 (57-15, D-14): on d0b0022ec cadence::tests::a_429_is_recorded_when_the_generate_future_is_dropped_mid_record and a_429_is_recorded_when_the_stream_future_is_dropped_mid_record ok (fix commit a10f57c7e); see 57-REGISTER-EVIDENCE.md",
    "recorded_at": "2026-11-04T20:51:02.196Z",
    "resolved_at": "2026-11-04T22:38:22.520Z"
  },
  {
    "id": 100,
    "kind": "deviation",
    "phase": "43",
    "file": "crates/paladin-storage/src/node_cache/redis.rs",
    "line": 306,
    "description": "43-REVIEW WR-01 (found live by the Phase 57 sweep, D-14): the node-cache fence marker TTL max(2 x entry ttl, 1 h) can outlive the cadence fencing counter max(10 x lock ttl, 1 h); for an entry ttl above 30 min the counter expires first, the next lock restarts at token 1 and put_fenced silently refuses every valid write until the marker expires. Fix: one shared definition and a marker capped below the counter (plan 57-16).",
    "status": "fixed",
    "reason": "Closed by Phase 57 (57-16, 57-11, D-14): fence_marker_never_outlives_the_counter_that_numbers_it ok on d0b0022ec (fix commit f0898155f, test commit aec444449); CI Redis Node Cache Contract Suite job 126917997409 in run 41927940508 on 4b115d511 ran fenced_write_after_the_counter_expires_is_accepted ok with no SKIP line (21 passed, 0 failed); see 57-REGISTER-EVIDENCE.md",
    "recorded_at": "2026-11-04T21:14:43.257Z",
    "resolved_at": "2026-11-04T23:19:41.387Z"
  },
  {
    "id": 101,
    "kind": "deviation",
    "phase": "38",
    "file": "crates/paladin-core/src/platform/container/cost.rs",
    "line": 147,
    "description": "38-REVIEW WR-01 (found live by the Phase 57 sweep, D-14): Cost::new and Add/AddAssign still accept a negative amount and the Cost rustdoc does not say so (latent: no current producer builds a negative Cost)",
    "status": "waived",
    "reason": "Re-homed: owner=owner (am0rfu5@protonmail.com), revisit=when any producer can build a negative Cost (refunds, credits), basis=38-REVIEW WR-01; register row 38 WR-01 (latent: no current producer builds a negative Cost). Class other, waived at the 57-10 triage (option-a, D-14) on 2026-11-04 and re-homed under Phase 57 D-03.",
    "recorded_at": "2026-11-04T22:34:42.640Z",
    "resolved_at": "2026-11-04T22:34:42.727Z"
  },
  {
    "id": 102,
    "kind": "deviation",
    "phase": "38",
    "file": "crates/paladin-llm/src/pricing.rs",
    "line": 69,
    "description": "38-REVIEW WR-02 (found live by the Phase 57 sweep, D-14): the unpriced-model warning capacity is a fixed process-wide 256 (only a suppressed log line)",
    "status": "waived",
    "reason": "Re-homed: owner=owner (am0rfu5@protonmail.com), revisit=when multi-tenant pricing or hot price reload is added, basis=38-REVIEW WR-02; pricing.rs doc comment (D-08, process-wide dedup is deliberate). Class other, waived at the 57-10 triage (option-a, D-14) on 2026-11-04 and re-homed under Phase 57 D-03.",
    "recorded_at": "2026-11-04T22:34:42.817Z",
    "resolved_at": "2026-11-04T22:34:42.915Z"
  },
  {
    "id": 103,
    "kind": "deviation",
    "phase": "51",
    "file": "src/infrastructure/web/agent_host.rs",
    "line": 201,
    "description": "51-REVIEW WR-02 (found live by the Phase 57 sweep, D-14): check_block_reasoning is a hand-rolled copy of the check_reasoning verdict and the fallback-hint wording lives in three places (verdicts agree on is_ok, wording and maintenance drift only)",
    "status": "waived",
    "reason": "Re-homed: owner=owner (am0rfu5@protonmail.com), revisit=next change to check_reasoning or the reasoning refusal wording, basis=51-REVIEW WR-02; register row 51 WR-02 (verdicts agree on is_ok, wording and maintenance drift only). Class other, waived at the 57-10 triage (option-a, D-14) on 2026-11-04 and re-homed under Phase 57 D-03.",
    "recorded_at": "2026-11-04T22:34:42.997Z",
    "resolved_at": "2026-11-04T22:34:43.078Z"
  },
  {
    "id": 104,
    "kind": "deviation",
    "phase": "41",
    "file": "src/infrastructure/web/run_api_wiring.rs",
    "line": 1106,
    "description": "41-REVIEW WR-02 (found live by the Phase 57 sweep, D-14): a transient DNS failure on the optional operator webhook host refuses boot",
    "status": "waived",
    "reason": "Re-homed: owner=owner (am0rfu5@protonmail.com), revisit=when boot-time DNS availability is reported as an operator issue, basis=41-REVIEW WR-02; T-41-38 (fail-closed at boot is the recorded intent, the send-time guard re-checks). Class other, waived at the 57-10 triage (option-a, D-14) on 2026-11-04 and re-homed under Phase 57 D-03.",
    "recorded_at": "2026-11-04T22:34:43.161Z",
    "resolved_at": "2026-11-04T22:34:43.245Z"
  },
  {
    "id": 105,
    "kind": "deviation",
    "phase": "41",
    "file": "src/config/treasurer.rs",
    "line": 865,
    "description": "41-REVIEW WR-03 (found live by the Phase 57 sweep, D-14): an unparsable APP_TREASURER_ALLOWANCE_WARN_AT is silently ignored",
    "status": "waived",
    "reason": "Re-homed: owner=owner (am0rfu5@protonmail.com), revisit=next configuration-docs pass over docs/src/getting-started/configuration.md lines 405-416, basis=41-REVIEW WR-03; MIGRATION M-B-38 (an unparsable env value is ignored, project-wide convention). Class other, waived at the 57-10 triage (option-a, D-14) on 2026-11-04 and re-homed under Phase 57 D-03.",
    "recorded_at": "2026-11-04T22:34:43.328Z",
    "resolved_at": "2026-11-04T22:34:43.415Z"
  },
  {
    "id": 106,
    "kind": "deviation",
    "phase": "41",
    "file": "src/application/services/treasurer/mod.rs",
    "line": 289,
    "description": "41-REVIEW WR-04 (found live by the Phase 57 sweep, D-14): the operator delivery is scheduled with the store clock and claimed with the process clock",
    "status": "waived",
    "reason": "Re-homed: owner=owner (am0rfu5@protonmail.com), revisit=when a PostgreSQL store clock skew is observed on operator notices, basis=41-REVIEW WR-04; register row 41 WR-04 (bounded delay of a best-effort alert). Class other, waived at the 57-10 triage (option-a, D-14) on 2026-11-04 and re-homed under Phase 57 D-03.",
    "recorded_at": "2026-11-04T22:34:43.501Z",
    "resolved_at": "2026-11-04T22:34:43.588Z"
  },
  {
    "id": 107,
    "kind": "deviation",
    "phase": "43",
    "file": "docs/src/getting-started/configuration.md",
    "line": 632,
    "description": "43-REVIEW WR-02 (found live by the Phase 57 sweep, D-14): the docs and the CadenceConfig module docs say enabled: false restores the previous behaviour, which no longer retries a 429",
    "status": "waived",
    "reason": "Re-homed: owner=owner (am0rfu5@protonmail.com), revisit=next docs pass (a two-sentence fix), basis=43-REVIEW WR-02; crates/paladin-llm/CHANGELOG.md lines 295-301. Class other, waived at the 57-10 triage (option-a, D-14) on 2026-11-04 and re-homed under Phase 57 D-03.",
    "recorded_at": "2026-11-04T22:34:43.672Z",
    "resolved_at": "2026-11-04T22:34:43.755Z"
  },
  {
    "id": 108,
    "kind": "deviation",
    "phase": "43",
    "file": "crates/paladin-storage/src/node_cache/redis.rs",
    "line": 160,
    "description": "43-REVIEW WR-07 (found live by the Phase 57 sweep, D-14): the node-cache fence marker key {entry key}:fence can collide with an entry key (unreachable from in-tree key producers)",
    "status": "waived",
    "reason": "Re-homed: owner=owner (am0rfu5@protonmail.com), revisit=when a caller can hand-compose a NodeCacheKey, or the marker key is next changed, basis=43-REVIEW WR-07; ADR-0058 line 273 (marker location, unreachable from in-tree key producers). Class other, waived at the 57-10 triage (option-a, D-14) on 2026-11-04 and re-homed under Phase 57 D-03.",
    "recorded_at": "2026-11-04T22:34:43.839Z",
    "resolved_at": "2026-11-04T22:34:43.922Z"
  },
  {
    "id": 109,
    "kind": "unmet-truth",
    "phase": "61",
    "file": "src/application/services/run/worker.rs",
    "line": 1229,
    "description": "Known defect (found by plan 61-07 fault matrix): a failed or errored AwaitingInput park write makes the redelivery run a plain engine resume on the AwaitingInput Waypoint, which the engine refuses, so record_engine_failure turns the parked run Failed (both fault modes, graph route). Pinned by known_defect_graph_awaiting_input_park_write_fault_fails_the_parked_run",
    "status": "fixed",
    "reason": "",
    "recorded_at": "2026-12-04T22:19:33.122Z",
    "resolved_at": "2026-12-07T00:33:04.722Z"
  },
  {
    "id": 110,
    "kind": "unmet-truth",
    "phase": "61",
    "file": "src/application/services/run/worker.rs",
    "line": 1438,
    "description": "Known defect (found by plan 61-07 fault matrix): a clear_pending_responses write that changes nothing after resume_with already completed the thread makes the redelivery call resume_with on a Completed thread, the engine refuses, and a completed run is recorded Failed. Pinned by known_defect_graph_resume_clear_write_fault_before_apply_fails_a_completed_run",
    "status": "fixed",
    "reason": "",
    "recorded_at": "2026-12-04T22:19:33.232Z",
    "resolved_at": "2026-12-07T00:33:04.817Z"
  },
  {
    "id": 111,
    "kind": "unrun-verify",
    "phase": "68",
    "file": ".planning/phases/68-local-embeddings-pr-68/68-HUMAN-RUNBOOK.md",
    "line": null,
    "description": "EMBED-10 real-weights run, token/vector checks, outbound-connection check and CI coverage figure await a person (68-HUMAN-EVIDENCE.md absent)",
    "status": "open",
    "reason": "",
    "recorded_at": "2026-12-15T02:00:33.096Z",
    "resolved_at": null
  },
  {
    "id": 112,
    "kind": "unrun-verify",
    "phase": "69",
    "file": ".planning/phases/69-credential-config-hygiene/69-VALIDATION.md",
    "line": null,
    "description": "A1: News API acceptance of the X-Api-Key header not checked against the provider (newsapi.org blocked)",
    "status": "open",
    "reason": "",
    "recorded_at": "2026-12-16T22:45:42.170Z",
    "resolved_at": null
  },
  {
    "id": 113,
    "kind": "unrun-verify",
    "phase": "69",
    "file": "k8s/server/worker-deployment.yaml",
    "line": null,
    "description": "Worker manifests never rendered or applied to a cluster (no kubectl, helm or kustomize); HYG-04 rests on the structural gate",
    "status": "open",
    "reason": "",
    "recorded_at": "2026-12-16T22:45:44.577Z",
    "resolved_at": null
  },
  {
    "id": 114,
    "kind": "unrun-verify",
    "phase": "69",
    "file": ".github/workflows/ci.yml",
    "line": null,
    "description": "69-18 (G-69-3): CI jobs Code Quality and Docker Integration Tests not yet read on a commit containing cc4a8a3f (no Docker daemon in the execution environment); Docker Integration Tests is unconfirmed until that run is green",
    "status": "open",
    "reason": "",
    "recorded_at": "2026-12-22T20:14:21.543Z",
    "resolved_at": null
  },
  {
    "id": 115,
    "kind": "stub",
    "phase": "70.1",
    "file": "src/application/cli/commands/muster.rs",
    "line": 161,
    "description": "analyze_task_with_llm calls no provider; --provider and --model change nothing (pre-existing; todo 2026-12-31-muster-has-no-llm-analysis-and-no-execute, Phase 71)",
    "status": "waived",
    "reason": "Re-homed: owner=repo maintainer, revisit=Phase 71, basis=owner ruling of 2027-01-01 (\"Approve grouping\", group B18 of the phase 70.1 open-defect triage: defer to Phase 71); todo .planning/todos/pending/2026-12-31-muster-has-no-llm-analysis-and-no-execute.md. Not accepted as final behaviour.",
    "recorded_at": "2026-12-31T16:14:56.916Z",
    "resolved_at": "2027-01-01T18:44:00.168Z"
  },
  {
    "id": 116,
    "kind": "stub",
    "phase": "70.1",
    "file": "src/application/cli/commands/muster.rs",
    "line": 467,
    "description": "execute_battalion runs nothing; --execute saves the file and ends with exit code 2 (pre-existing; todo 2026-12-31-muster-has-no-llm-analysis-and-no-execute, Phase 71)",
    "status": "waived",
    "reason": "Re-homed: owner=repo maintainer, revisit=Phase 71, basis=owner ruling of 2027-01-01 (\"Approve grouping\", group B18 of the phase 70.1 open-defect triage: defer to Phase 71); todo .planning/todos/pending/2026-12-31-muster-has-no-llm-analysis-and-no-execute.md. Not accepted as final behaviour.",
    "recorded_at": "2026-12-31T16:14:57.066Z",
    "resolved_at": "2027-01-01T18:44:00.383Z"
  },
  {
    "id": 117,
    "kind": "stub",
    "phase": "70.1",
    "file": "src/application/cli/commands/muster.rs",
    "line": 437,
    "description": "muster 'Edit configuration?' opens no editor and keeps the generated text (pre-existing; documented in cli-muster.md)",
    "status": "waived",
    "reason": "Re-homed: owner=repo maintainer, revisit=Phase 71, basis=owner ruling of 2027-01-01 (\"Approve grouping\", group B18 of the phase 70.1 open-defect triage: defer to Phase 71); todo .planning/todos/pending/2026-12-31-muster-has-no-llm-analysis-and-no-execute.md. Not accepted as final behaviour.",
    "recorded_at": "2026-12-31T16:14:57.178Z",
    "resolved_at": "2027-01-01T18:44:00.552Z"
  },
  {
    "id": 118,
    "kind": "deviation",
    "phase": "70.1",
    "file": "src/application/cli/commands/arsenal.rs",
    "line": 256,
    "description": "arsenal list and arsenal test panic on a long non-ASCII tool description (pre-existing, found by plan 70.1-07, not fixed)",
    "status": "fixed",
    "reason": "",
    "recorded_at": "2026-12-31T19:08:48.883Z",
    "resolved_at": "2027-01-01T18:44:00.772Z"
  },
  {
    "id": 119,
    "kind": "unmet-truth",
    "phase": "70.1",
    "file": "docs/src/appendix/cli-onboarding.md",
    "line": null,
    "description": "DOCS-17 left Pending by 70.1-09: the sample screens and prose of steps 1 to 4 still describe what the onboarding wizard does not do",
    "status": "fixed",
    "reason": "70.1 gap closure, gap 1 (2027-01-01): steps 1 to 4 and 6 of the page, the step 5 prompt, the step 7 screen and the troubleshooting section were rewritten from onboarding.rs and from runs of the built binary through a pseudo-terminal. The all-keys-validated lines come from code and unit tests only. DOCS-17 awaits re-verification.",
    "recorded_at": "2026-12-31T20:18:13.123Z",
    "resolved_at": "2027-01-01T01:26:37.068Z"
  }
]
````

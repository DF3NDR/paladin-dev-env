# Project Research Summary

**Project:** Paladin, milestone v0.12.0 "Hardening, Provider Completion and Local Embeddings"
**Domain:** Published Rust hexagonal multi-agent orchestration framework (12 crates, lockstep 0.11.1 -> 0.12.0), brownfield hardening plus provider and embedding features
**Researched:** 2026-12-02
**Confidence:** MEDIUM-HIGH. HIGH for dependency and repo facts. MEDIUM for the OpenAI Responses wire (official docs hosts unreachable). LOW for the short list collected below.

This replaces the stale v0.11.0 summary. Detail is in STACK.md, FEATURES.md, ARCHITECTURE.md and PITFALLS.md.

## Executive Summary

v0.12.0 is a hardening release with three feature tracks. The hardening half is forced by the RustSec register. It has three major dependency migrations: `rmcp` 2 -> 3, `sqlx` 0.8 -> 0.9, and `utoipa` 5 -> 6. The utoipa move also needs the `utoipa-axum` 0.3 and `utoipa-swagger-ui` 10 companions that the todo omitted. It also needs a governed disposition for `chrono` and `chrono-tz`. The feature half is z.ai as a full provider (`LlmConfig.zai`), the OpenAI Responses wire for the pro tier, a reasoning-budget policy, and the offline `LocalEmbeddingAdapter` from PR #68. Durable-runtime defects and the base-layer retirement ride alongside. No new crates or provider SDKs are needed. Every feature extends existing adapters in `paladin-llm`.

The most important finding is that the security upgrade is secretly a toolchain decision. `sqlx` 0.9.1 declares `rust-version = 1.94.0` against a workspace MSRV of 1.88. Bumping `sqlx` alone also does not clear RUSTSEC-2026-0459, because the lock stays on `libsqlite3-sys` 0.30.1 until it is explicitly updated and floored. All four researchers recommend raising MSRV to 1.94 via an ADR. That raise also removes the stated reason for the PR #68 `fastembed`/`ort` exact pins.

The second finding is that the project's own gates are blind to most of this milestone. `make api-surface` is facade-only and default-features, so it cannot see `LlmConfig.zai`, base-layer removal, the Responses wire or the feature-gated embedder. `check-migration-allowlist.sh` reads only MIGRATION.md section 11.2 and passes silently when that heading is missing (todo R-35). Gate repair must come before any deliberate semver break.

Recommended approach: open with owner decisions and gate repair, then take `rmcp` immediately, because it is the only live exposure and is MSRV-neutral. Run durable-runtime fixes and provider work in parallel with the dependency chain. Serialise `sqlx` plus MSRV, then `utoipa`, then rebase PR #68 on the settled lockfile. Finish with a release phase that rehearses on an rc tag. The main risks are:
- **Money:** a retried pro-tier call is a second invoice, and a naive worker write reorder causes re-execution and double settlement.
- **Silent gate passes:** R-35, a green-but-blind `make api-surface`, and crate-level advisory liveness checks.
- **Live-key dependencies:** z.ai and pro-tier seeded rows cannot exist without operator probes under ADR-0061.

## Key Findings

### Recommended Stack (STACK.md)

The stack researcher compile-trialled all four migrations in a scratch copy of `main` (HIGH). ARCHITECTURE and PITFALLS built nothing.

**Core changes:**
- **`rmcp` `=2.1.0` -> `"3.12"` (caret).** This clears RUSTSEC-2026-0462 (unbounded response buffering, live), -0457 and -0461. It needs three real edits:
  - Rename `ClientInfo` to `ClientConfig`. The deprecated alias fails `clippy -D warnings`.
  - Change the return type of `MCPClient::server_capabilities()` to `Option<Arc<ServerPeerInfo>>`.
  - Make the test fixture's `call_tool` return `CallToolResponse`.
- **`sqlx` `"0.9"` with `runtime-tokio` + `tls-rustls-ring-webpki`.** `runtime-tokio-rustls` no longer exists. It needs 3 `QueryBuilder<'_, X>` lifetime edits and 2 test `.sql().as_str()` edits. All query call sites are literals, so `SqlSafeStr` is a no-op.
- **`libsqlite3-sys` direct floor `">=0.39.0, <0.41"`** in `paladin-storage` and `paladin-memory`. It resolves to 0.40.0.
- **`utoipa` 6.0.0 + `utoipa-axum` 0.3.0 + `utoipa-swagger-ui` 10.0.2, together.** There are zero Rust source edits. `openapi.json` drifts by 72 lines (`{"type":"null"}` moves last in nullable `oneOf`). This retires six `zip` rows, and `zip` must lock at 9.0.5 or higher.
- **`chrono` stays on 0.4.x** under a governed exception (RUSTSEC-2026-0543, no patch exists).
- **Lockfile hygiene:** `cargo update -p rustix -p event-listener -p serial_test`.
- **Local embeddings:** keep `fastembed =7.1.0`, `ort =2.0.0-rc.13`, `sha2 0.10`, `load-dynamic`.
  - `ort` 2.0 has no stable release.
  - `load-dynamic` keeps every HTTP/TLS client out of the tree.
  - Do not add `local-embeddings` to `full`.

**Do not add:** `async-openai` or any provider SDK, `mysql-rsa`, rmcp `auth`, `tls-rustls-aws-lc-rs`, workspace-wide `time`/`jiff`, or a direct `zip` dependency.

### Expected Features (FEATURES.md)

**Must have:**
- **Responses wire inside `OpenAIAdapter`** for `generate` and `generate_stream`:
  - per-model wire selection
  - nested `reasoning.effort`
  - `max_output_tokens`
  - status, refusal and usage mapping, with no reasoning-token double count
  - explicit `store:false`
  - no tool-calling capability flags
  - vision and `response_format` either mapped or refused before HTTP
  - a longer pro-tier timeout
  - a typed "needs the Responses wire" error on a chat 404
- **`llm.zai` block:**
  - `${ZAI_API_KEY}` placeholder with env fallback
  - semver hygiene (MIGRATION section 12 `Y` row, allowlist)
  - swap-matrix and docs rows for ten providers
  - finish-reason mapping (`sensitive` maps to ContentFilter, and `model_context_window_exceeded` must not map to `Length`)
  - default-model refresh (docs list `glm-5.4`, the adapter pins `glm-5.3`)
- **Reasoning-budget policy:** default is no behaviour change, with an `ignore`/`warn`/`refuse` policy and an opt-in `raise`. It also covers enriched `EmptyCompletion` and docs for the OpenAI compiled 4096 default trap.
- **Local embedder rebased:** typed setup errors, an honest platform scope, a setup recipe, the `#[ignore]` inventory, and honest coverage handling.
- **Operator-gated:** live probes and seeded rows for the pro tier and z.ai (ADR-0061).

**Should have (P2):**
- reasoning summaries (opt-in)
- numeric reasoning floors and effort-to-share advisory
- local `token_count` and truncation signalling
- z.ai Coding Plan recipe

**Defer to v0.13+:**
- background mode for pro calls
- wire tool calling
- `EmbeddingPort` query/document asymmetry
- a second local model spec and per-platform runtime pins
- opt-in retry-with-larger-budget

**Anti-features to hold the line on:**
- `previous_response_id` chaining
- hosted tools
- name-sniffing wire routing
- a Chat-to-Responses bridge for existing models
- silently raising a caller's `max_tokens`
- seeding rows from vendor docs without a probe
- runtime model download

### Architecture Approach (ARCHITECTURE.md)

No new crates, and dependency direction is unchanged. The Responses API is a second wire inside `OpenAIAdapter`, not a second adapter. A second adapter would add:
- a second `LlmConfig` field, which is another semver break
- a feature flag and a factory row
- a swap-matrix row
- a split Cadence 429 budget

The wire selector checks an operator override on the `#[non_exhaustive]` `ModelOverride`, then a crate-private list of Responses-only ids, and otherwise falls back to Chat. First extract the shared HTTP and error plumbing out of the 4443-line `adapter.rs` in a no-behaviour commit. PR #68 placement is correct, and a trial merge conflicts in exactly three files: `Cargo.lock` and two CHANGELOGs.

**Workstreams:**
- **WS1:** dependency migrations
- **WS2/WS3:** Responses wire and z.ai
- **WS4:** local embeddings
- **WS5:** durable-runtime defects, including FIXES-04
- **WS6:** base-layer retirement
- **Gate scaffolding:** MIGRATION section 12, the allowlist script re-point, and the semver baseline re-pin

There are three deliberate semver breaks, not one: `LlmConfig.zai`, `RunStatusValue::Cancelled`, and base-layer removals. Dependency majors that appear in public signatures are invisible to every gate and need manual MIGRATION rows. These are `from_pool(SqlitePool)`, `OpenApiRouter`, `utoipa::openapi::OpenApi` and the rmcp types.

### Critical Pitfalls (PITFALLS.md)

1. **The sqlx bump is an MSRV bump to 1.94 and breaks Docker.** Three Dockerfiles use `rust:1.93`, and `cargo install --locked sqlx-cli` fails. About 25 docs and the CI literals name 1.88, and no gate checks them. Decide by ADR, then change every literal together.
2. **`libsqlite3-sys` stays at 0.30.1.** Run `cargo update -p libsqlite3-sys`, add the floor, and assert with `cargo tree -i`.
3. **Exception-register hygiene.** Remove each row in the same commit that moves the lock, across three mirrored files.
   - The register guard is crate-level, not version-level.
   - `review_date` is decorative: twelve rows lapse on 2026-12-31 and the rmcp rows lapse at the milestone start.
   - The `paste` and `rsa` rows change status as side effects.
4. **A retried pro call is a second invoice.**
   - Usage arrives on `completed`, `incomplete` and `failed`.
   - EOF without a terminal event is an error.
   - There is no retry on a pro timeout.
   - Reasoning tokens are already inside `output_tokens`.
5. **Gates that cannot see or cannot fail.**
   - `make api-surface` goes green while blind to these changes.
   - R-35 and R-36 let a mis-pointed allowlist check pass.
   - A crate-wide semver `allow` is a blanket.
   - The required `Semver Checks (vs v0.11.0)` context cannot be renamed without the maintainer's ruleset edit.
6. **rmcp re-introduction paths.**
   - The 16 MiB / 64 KiB caps live only in rmcp's own client.
   - A custom client or the `auth` feature re-opens -0462 and -0457.
   - Same-origin redirect following needs a wiremock test.
   - rmcp error text must be redacted before it is bounded.

## Implications for Roadmap

### Phase A: Owner decisions, ADRs and gate repair
- **Rationale:** Every downstream phase depends on decisions the owner has not made and on gates that cannot currently fail.
- **Delivers:**
  - ADRs for MSRV 1.94, chrono/chrono-tz, rmcp pin policy and base-layer A/B/C.
  - MIGRATION.md section 12 skeleton.
  - `check-migration-allowlist.sh` re-pointed, with R-35 and R-36 fixed and proven red on planted defects.
  - Register guard comparing the locked version to the patched range and failing on an expired `review_date`.
  - Semver re-pin sequencing.
  - The 33 hygiene todos triaged into themed phases.
- **Avoids:** Pitfalls 5, 6, 9, 12.

### Phase B: rmcp 2 -> 3.12 (live exposure)
- **Rationale:** It is the only live advisory, it is facade-only, and it is MSRV-neutral.
- **Delivers:**
  - `ClientConfig` rename.
  - `server_capabilities()` change with a MIGRATION row.
  - Failure fixtures re-proven red then green.
  - Endless-body size-cap test.
  - Cross-origin redirect test.
  - Typed error mapping with redaction.
  - Test that no web DTO carries an MCP URL.
  - Both rmcp exception rows deleted.
- **Avoids:** Pitfall 4.

### Phase C: Durable-runtime correctness (parallel to the dependency chain)
- **Rationale:** It is independent of sqlx. Landing it first gives sqlx a regression net, and if the atomic-port option is chosen it must land before sqlx.
- **Delivers:**
  - Outcome-loss fix (see Disagreement 1).
  - Cancellation-safe `AdmissionSettlement`.
  - ADR-0058 (g) fence decision.
  - De-flaked cancel and treasury tests, with 20 full-binary runs.
  - FIXES-04 with a `Y` row.
- **Avoids:** Pitfall 11.

### Phase D: Base-layer retirement (conditional on owner choice)
- **Rationale:** It must precede sqlx if B or C is chosen, because `from_pool` lives in the content repositories that retirement may delete.
- **Delivers:** removals with `Y` rows and allowlist entries across four crates, plus a new `entity_rename_guard` rule. ARCHITECTURE's fallback recommendation is C-minus.

### Phase E: sqlx 0.9 + MSRV 1.94, then the utoipa trio
- **Rationale:** sqlx cannot compile at 1.88, so it and the MSRV raise are one step. utoipa follows. Both must land before PR #68 so its lock resolves once.
- **Delivers (sqlx):**
  - Feature change and `libsqlite3-sys` floor.
  - MSRV literals in the manifest, CI, three Dockerfiles, devcontainers and docs.
  - A 0.8-era database upgrade test for every migrator.
  - `mysql-rsa` left off.
  - A concurrent-writer SQLite contract run.
- **Delivers (utoipa):**
  - Measured spec diff first, with every hunk classified.
  - Regenerated `openapi.json` committed reviewed.
  - v0.9 golden untouched.
  - SDK-smoke green.
  - MIGRATION row for the public types.
  - Six `zip` rows removed.
  - `paste` row handled (Disagreement 10).

### Phase F: Provider completion (z.ai, Responses wire, reasoning budget)
- **Rationale:** It can run alongside C to E but must follow A. Do z.ai first because it carries the `Y` row, then Responses. The first plan is the dated live probe with a spend ceiling.
- **Delivers:**
  - Code, config and mock-vendor tests land unprofiled.
  - Seeded rows form a separate human-gated tail.
  - Pro price rows, or fail-closed for the four pro ids.
- **Avoids:** Pitfall 10.

### Phase G: Local embeddings (PR #68) on the settled lockfile
- **Rationale:** Its 27 to 29 new packages and its `make deny` verdict only mean something on the final graph.
- **Delivers:**
  - Take `main`'s lock and let cargo add packages once.
  - Typed setup errors.
  - Platform-scope decision.
  - Setup recipe.
  - `paste` row restored with `tokenizers` provenance.
  - Docs gaps closed.
  - `--all-features` clippy and doc bars.
  - Human-run real-weights evidence recorded as `human_needed`.
- **Avoids:** Pitfall 8.

### Phase H: Hygiene tail (2-3 themed phases) and Release
- **Rationale:** Split the 33 todos by theme, not as one phase.
- **Delivers:**
  - MIGRATION notes for the behaviour-change items.
  - Version bump and `openapi.json` info.version.
  - `check-semver` with the `Y` rows set-equal.
  - Offline reproduction of release blockers, then a `v0.12.0-rc.N` rehearsal tag.
  - Retirement of the crate-wide semver allows.
  - Registry read-back of 12/12 crates.
- **Avoids:** Pitfalls 12-15.

### Phase Ordering Rationale
- Gate repair comes first.
- rmcp comes first among the migrations.
- Runtime fixes and the base-layer decision come before sqlx.
- sqlx and MSRV move together, then utoipa, then PR #68.
- Provider work is parallelisable.
- Release comes last.

### Research Flags
**Needs deeper research or measurement:**
- **Phase E, sqlx:**
  - 0.8-to-0.9 in-place upgrade: checksums, the #4367 filename rule, the `no_tx` marker.
  - The `mysql-rsa` decision.
  - Unlock-notify behaviour under concurrent writers.
- **Phase E, utoipa:** a measured spec diff.
- **Phase F:**
  - Live probe first.
  - Streaming event set, tool-schema shape and pro timeouts.
  - z.ai stop-sequence cap and quota bodies.
- **Phase G:**
  - Platform scope and per-arch pins.
  - ONNX telemetry variable.
  - Human real-weights run.
- **Phases A and D:** a discuss-phase for base-layer A/B/C.

**Standard patterns (skip research):**
- **Phase B:** compile-fix and one redirect test.
- **Phase C:** standard atomic-write and idempotent-redelivery patterns, but resolve Disagreement 1 first.
- **Phase H:** established house patterns.

## Disagreements Between Research Files

1. **Worker nack-and-redeliver outcome-loss fix.**
   - ARCHITECTURE says to reorder so `record_outcome` runs before the terminal `update_status`, matching the halted/cancelled branch at `worker.rs:1509-1527`. That needs no port change and no semver row, and it keeps the atomic `finish` method as an escalation.
   - PITFALLS says a reorder is a trap. The status write can then fail, the run is redelivered still `Running`, and the agent re-executes, which means a second LLM spend and a second Treasurer settlement. It wants an atomic status-plus-outcome operation on `RunRepositoryPort`, with the contract-suite clause first and idempotent redelivery.
   - **Synthesis:** do not ship the reorder alone. Plan the atomic port operation as the default. Let the planner fall back to the reorder only if fault injection at every write proves at most one execution and one settlement.
   - If the atomic method is chosen, it must land before sqlx, and ARCHITECTURE's "no semver row" claim no longer holds.
2. **chrono-tz.**
   - STACK says to replace it in `cron.rs` only, via `croner` 5.0.1 with the `jiff` feature. This is MEDIUM-LOW because it was not compile-tested. The reason is that chrono-tz no longer tracks IANA updates, so stale DST rules are a correctness risk.
   - PITFALLS says only that it is separable, and notes that `croner` is generic over chrono `TimeZone`, so replacing chrono-tz means a custom `TimeZone` or replacing `croner`. It wants a timeboxed decision with an exception fallback.
   - ARCHITECTURE recommends a governed exception for both, and says replacing chrono-tz alone retires neither advisory. Strictly it would retire -0555 but not -0543.
   - **Synthesis:** chrono is a governed exception, unanimously. For chrono-tz, run a timeboxed croner 5 + jiff spike. Take it if it compiles cleanly, otherwise use a governed exception with a stale-tzdata note.
3. **Build order.**
   - STACK: rmcp, then MSRV + sqlx, then utoipa, then cron, then hygiene, then PR #68.
   - ARCHITECTURE: gate step 0, then rmcp / runtime defects / decisions in parallel, then base-layer, sqlx + MSRV, utoipa, PR #68, z.ai then Responses, hygiene, release.
   - PITFALLS: decisions and gates, rmcp, sqlx, utoipa, PR #68, with provider and runtime phases parallel.
   - All three agree on rmcp first, sqlx before utoipa, PR #68 after the majors, and release last. The phases above follow ARCHITECTURE's step 0 and base-layer-before-sqlx constraint, plus PITFALLS' parallelism.
4. **sqlx `sqlite` feature.** STACK and ARCHITECTURE keep `sqlite`. PITFALLS prefers explicit `sqlite-bundled` to avoid load-extension and changed lock-wait behaviour. ARCHITECTURE marks "0.8 had unlock-notify always on" as UNVERIFIED. Decide in the sqlx phase after a concurrent-writer contract run, with `sqlite-bundled` as the lower-surface default.
5. **rmcp pin.** STACK says caret `"3.12"`. ARCHITECTURE says keep the exact-pin habit. PITFALLS says decide once in the ADR, noting that an exact pin makes every future advisory a Paladin release. The synthesis is caret, with a floor of 3.9.0 and a target of 3.12.x.
6. **Responses wire selector.** FEATURES wants a new field on `ModelProfile`, which is a public surface change in paladin-ports. ARCHITECTURE keeps it out of `ModelProfile`. It uses a `ModelOverride` override plus a crate-private list, so it works for unprofiled pro models and is additive. The synthesis is ARCHITECTURE's placement.
7. **Background mode.** FEATURES calls it an anti-feature this milestone. STACK and PITFALLS leave it as a plan-time option. The synthesis is streaming plus a per-model timeout plus no retry on timeout. Defer background mode unless the probe shows streaming cannot hold a pro call.
8. **`server_capabilities()` public-API treatment.** STACK says `make api-surface-update` is needed. ARCHITECTURE says `MCPClient` is `#[doc(hidden)]` and absent from `.project/current-exports.txt`, so only a MIGRATION 12.3 row is needed. All three agree on the MIGRATION row. Run `make api-surface` to settle the rest.
9. **`event-listener` after the sqlx bump.** ARCHITECTURE expects it to leave with sqlx 0.8. STACK's trial showed it stays at 5.4.1. Trust the trial.
10. **`paste` row (RUSTSEC-2024-0436).** PITFALLS says it goes stale on the utoipa PR. STACK says `tokenizers` re-adds it with PR #68 because `deny.toml` uses `all-features = true`. Plan for it to return in Phase G.
11. **ORT telemetry guard.** ARCHITECTURE and PITFALLS treat `ORT_DISABLE_TELEMETRY=1` as a prerequisite to document. FEATURES could not verify the variable. It found that ONNX Runtime documents telemetry for Windows builds only, so the guard may be pure friction on Linux, the only supported platform. This is unresolved.
12. **PR #68 package counts.** 27 (PITFALLS), 29 (ARCHITECTURE), about 65 (STACK, `cargo tree` diff). These use different counting bases, so it is not a real conflict.
13. **Compile-trial status.** Only STACK reports a compile trial. ARCHITECTURE and PITFALLS built nothing. Their conclusions are consistent.

## Owner Decisions Required

1. **MSRV 1.88 -> 1.94.** All four researchers recommend it. The alternative is sqlx 0.8.6 with RUSTSEC-2026-0459 as a governed exception for another milestone. It is a consumer-visible break and needs an ADR, MIGRATION and CHANGELOG entries, and Dockerfile/devcontainer updates.
2. **Base-layer retirement: A, B or C.** This blocks Phase D and its ordering against sqlx. ARCHITECTURE's fallback is C-minus.
3. **chrono / chrono-tz.** chrono is a governed exception, with a named review trigger. For chrono-tz, choose between croner 5 + jiff and a second exception.
4. **rmcp target and pin.** Floor 3.9.0, target 3.12.x, caret versus exact.
5. **PR #68 gaps.**
   - (a) The Linux-only runtime-library pin: document it as such or add per-target specs. The release ships amd64 and arm64.
   - (b) Whether `local-embeddings` joins `full`. STACK and PITFALLS say no.
   - (c) Whether to keep the `fastembed =7.1.0` / `ort rc.13` pins now that the MSRV rationale lapses. STACK and ARCHITECTURE say keep them and change the comment.
   - (d) Typed setup error: a new `EmbeddingError` variant versus `LocalEmbeddingError` from the constructor.
   - (e) Telemetry guard: keep it with a cited source, or relax it on non-Windows.
6. **Live-probe keys.** An OpenAI key with pro-tier access, with a spend ceiling, and a `ZAI_API_KEY`. Without them, models stay unprofiled and explicit effort is refused.
7. **`mysql-rsa` off.** This retires RUSTSEC-2023-0071. Confirm the MySQL deployment uses TLS.
8. **Responses-wire scope.**
   - Vision and `response_format`: map or refuse in the first release.
   - `store` default (false) and its scope.
   - Defer background mode.
9. **Reasoning-budget default and the OpenAI 4096 default** on the new wire.
10. **Lapsing exception rows.** Twelve rows lapse on 2026-12-31: rsa, tokio-tar, lopdf, two quick-xml, smartstring, dotenv, fxhash, number_prefix, rustls-pemfile, paste, unsafe-libyaml. Re-date each with a reason or retire it, with no drive-by migrations.
11. **Maintainer-only acts.** Ruleset context rename sequence, merge, tags, sign-off boxes, and the Codecov upload.
12. **`LlmConfig` future breaks.** ARCHITECTURE says not to make it `#[non_exhaustive]`, because that breaks `..LlmConfig::default()`. PITFALLS raises it as a way to make z.ai the last such break. The default is to accept one `Y` row.

## Confidence Assessment

| Area | Confidence | Notes |
|------|------------|-------|
| Stack | HIGH (migrations), MEDIUM (Responses wire, croner 5 + jiff) | Registry, upstream tags, RustSec clone and a compile trial. The rmcp test/example edit list may be incomplete. croner 5.0.0 is 11 days old. |
| Features | MEDIUM | z.ai was read on docs.z.ai. OpenAI, OpenRouter and Anthropic hosts were unreachable, so those claims rest on search digests. |
| Architecture | HIGH for tree facts, MEDIUM for migration effort | Paths, anchors and `git merge-tree` were read directly. Migration effort comes from changelogs. |
| Pitfalls | HIGH for repo and upstream facts, MEDIUM for inference, LOW for Responses specifics | Nothing was built or run. |

**Overall confidence:** MEDIUM-HIGH. The roadmap structure is well supported. The open items are owner decisions and live-key evidence.

### LOW-confidence or unverified claims (collected)

**Hosts unreachable:**
- `platform.openai.com`, `developers.openai.com`, `openrouter.ai` and `docs.anthropic.com` (FEATURES, PITFALLS).
- `rustsec.org` (STACK, PITFALLS), which was replaced by an advisory-db clone.
- `ort.pyke.io` (STACK).

`cargo-deny`, `cargo-audit` and `cargo-semver-checks` were not installed in any session. Advisory and licence status came from the DB and crates.io metadata only.

**OpenAI Responses:**
- Streaming event payloads for `response.incomplete` and `response.failed`.
- `incomplete_details.reason` values.
- `usage` fields beyond the OpenAPI snapshot, and the tool-schema shape.
- `reasoning.summary` availability and org verification.
- Whether `background:true` requires `store:true`.
- The full Responses-only model-id list (codex and o-series are [L]).
- Idempotency-key honouring.
- `reasoning.encrypted_content` round-trip with `store:false`.
- Pro efforts (`gpt-5.5-pro` medium/high/xhigh, `gpt-5-pro` high only) and whether pro calls exceed 300 s. These are MEDIUM from search digests.

**Reasoning-budget background:**
- The OpenRouter 1024-128000 clamp.
- The two conflicting DeepSeek default-cap pages.
- Anthropic `budget_tokens < max_tokens` from secondary sources.
- "No framework silently raises a cap", which is absence of evidence.

**z.ai:**
- The 429 balance-versus-rate split is an inference.
- The stop-sequence cap (4 versus 1) needs the live probe.
- No documented reasoning-token count.
- Whether `glm-5.4` is the right default.

**Local embeddings:**
- The `ORT_DISABLE_TELEMETRY` variable and whether Linux builds carry telemetry.
- The hash-then-`dlopen` window.
- Licences and advisories for the new packages were checked by name and metadata only.
- C toolchain presence in every CI image.
- The `cargo tree --offline` test on a cold cache.
- The real ONNX path never runs in CI.
- Whether Sanctum/Garrison actually compares `model_name`.

**rmcp:**
- 3.6.0 same-origin redirect following and 3.11.0 "reject unadvertised capabilities" come from changelog lines only.
- Whether 3.10 to 3.12 fixed more advisories is UNVERIFIED in ARCHITECTURE. STACK reports none open against 3.12.0.

**Other dependency claims:**
- `croner` 5 + `jiff` call shapes and `TimeSearchLimitExceeded` mapping.
- The `libsqlite3-sys` floor mechanism, and the `cargo-deny` syntax for a version-ranged ban.
- sqlx upgrade-in-place behaviour from a 0.8.6 database.
- Unlock-notify timing.
- MySQL `caching_sha2_password` without `mysql-rsa`.
- MySQL text-column inference.

**Other:**
- `v0.11.1` crates.io availability for the R-78 re-pin.

### Gaps to Address
- Resolve the owner decisions in the Phase A discuss step before dependent phases are planned.
- Keep seeded rows as a separate evidence-gated plan.
- Make the first Phase F plan the dated probe. Do not turn [M] or [L] Responses items into requirements before it runs.
- Verify the Sanctum/Garrison model-identity check in Phase G.
- The acceptance test for Phases B and E is `cargo check --workspace --all-features --all-targets`, plus `make security` and `scripts/check-advisory-register.sh` after each step.
- For every item, run `scripts/check-semver.sh --package <published name>` (`paladin-ai-core`, not `paladin-core`). A green api-surface is not review evidence.
- Consider adding the MSRV literal to `check-version-strings`.

## Sources

**Primary (HIGH):**
- crates.io API for the migrated and new crates.
- Upstream source and changelogs for sqlx v0.8.6 and v0.9.1, the rmcp SDK 2.1.0 to 3.12.0, utoipa, and ort `SECURITY.md`.
- The RustSec advisory-db clone dated 2026-12-02.
- The repo tree and PR #68 via `git fetch`, `git show` and `git merge-tree`.
- docs.z.ai pages, read 2026-12-02.
- chronotope/chrono issue #1768.
- STACK's compile and test trial at `1539637`.

**Secondary (MEDIUM):**
- OpenAI model and Responses guides via search digests.
- The rmcp 3.0.0 release notes.
- The OpenAI OpenAPI snapshot (v2.3.0).
- Framework behaviour from the Vercel AI SDK, LiteLLM, rust-genai and OpenRouter, via search digests.

**Tertiary (LOW):**
- Recalled OpenAI behaviours.
- ONNX `Privacy.md` telemetry scope.
- DeepSeek and OpenRouter default-cap figures.

*Research completed: 2026-12-02. Ready for roadmap: yes, after the owner decisions are collected in Phase A.*

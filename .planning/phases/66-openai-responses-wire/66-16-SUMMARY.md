---
phase: 66-openai-responses-wire
plan: 16
subsystem: openai-responses-wire
tags: [openai, responses-wire, docs, migration, changelog, phase-gates, resp-09, resp-10, adr-0061]
status: complete

requires:
  - phase: 66-openai-responses-wire
    provides: "plans 66-14 and 66-15: the seeded pro rows, the owner's 18 rulings and their application in code"
provides:
  - "The docs, MIGRATION and both CHANGELOGs describe the post-probe wire truthfully, citing 66-SEED-PROBE.md and 2026-12-10"
  - "A recorded statement, in the example config and the Treasurer pricing guide, that no owner-attested pro-tier price exists"
  - "Every phase gate run on the final tree, with one failing gate (make security: five lettre advisories, out of scope) surfaced and logged"
affects: [phase 66 verifier, phase 67 (default max_tokens follow-up), whoever bumps the lettre lockfile entry]

tech-stack:
  added: []
  patterns:
    - "A ruled-but-unmeasured value keeps its label in the docs and says what the transcript lacks"

key-files:
  created: []
  modified:
    - config.example.yml
    - docs/src/getting-started/configuration.md
    - docs/src/user-guides/switching-providers.md
    - docs/src/user-guides/reasoning-effort.md
    - MIGRATION.md
    - CHANGELOG.md
    - crates/paladin-llm/CHANGELOG.md
    - .planning/phases/66-openai-responses-wire/deferred-items.md

key-decisions:
  - "No price row was written anywhere: the owner supplied none on 2026-12-10, so Task 1 records that fact in the example config and the pricing guide instead of copy-paste rows"
  - "RESP-09 stays Pending: its text says price rows are seeded from the probe, and none were"
  - "The failing make security gate was not fixed or allow-listed: the plan says to surface a failing gate, and the five lettre advisories are two days old and unrelated to Phase 66"

requirements-completed: [RESP-10]  # RESP-10 was already complete; RESP-09 stays Pending, see Operator-gated requirements

coverage:
  - id: D1
    description: "The docs state which pro ids are profiled, the kept timeout and line cap (both without long-call evidence), the three summary levels, and that no price row exists; no sentence calls a value measured that the transcript does not show"
    requirement: RESP-10
    verification:
      - kind: unit
        ref: "cargo test -p paladin-llm --all-features --lib registry::switching_page_tests (15 passed) and registry::reasoning_page_tests (15 passed)"
        status: pass
      - kind: other
        ref: "make check-doc-config (162 blocks, 0 failed); make check-doc-models (0 deprecated literals)"
        status: pass
    human_judgment: true
    rationale: "Whether each sentence is a faithful reading of the transcript is a reviewer's judgement, not a mechanical check"
  - id: D2
    description: "MIGRATION 12.1 M-B-71 and the amended M-B-67, M-B-70 and 12.5 rows, and both CHANGELOGs, record the post-probe behaviour changes that landed in 66-14 and 66-15 and none that did not"
    requirement: RESP-10
    verification:
      - kind: other
        ref: "./scripts/check-migration-allowlist.sh and make check-changelogs exit 0; grep -c '66-SEED-PROBE.md' prints MIGRATION.md 4, CHANGELOG.md 2, crates/paladin-llm/CHANGELOG.md 3"
        status: pass
    human_judgment: false
  - id: D3
    description: "No price is written or compiled in"
    requirement: RESP-09
    verification:
      - kind: other
        ref: "git diff --stat 303ad63 HEAD -- crates/ lists crates/paladin-llm/CHANGELOG.md only; cargo test -p paladin-ai --test config_example_roundtrip (16 passed)"
        status: pass
    human_judgment: false
  - id: D4
    description: "Every phase gate on the final tree"
    verification:
      - kind: other
        ref: "see ## Gates: all pass except make security (and make deny), which fail on five lettre advisories"
        status: fail
    human_judgment: false

duration: about 1 h 30 min
completed: 2026-12-11
---

# Phase 66 Plan 16: Close-out Summary

The docs, MIGRATION and both CHANGELOGs now describe the Responses wire as the 2026-12-10 probe and the owner's rulings left it, no price row was written because the owner supplied none, and every phase gate passes on the final tree except `make security`, which fails on five `lettre` advisories published after the phase's work.

## Tasks and commits

| Task | Commit | Content |
|------|--------|---------|
| 1 (tracer) | `69e543a` | No price rows exist; a note in `config.example.yml` and in `### Treasurer pricing` says so |
| 2 | `5d40071` | Post-probe status in switching-providers, reasoning-effort, MIGRATION (new M-B-71, amended M-B-67, M-B-70, 12.5, step 22) and both CHANGELOGs |
| 3 | `717dd3d` | Gates run; the failing one logged in `deferred-items.md` (this plan changes no code) |

Tracer gate (autonomous form, as in 66-11 and 66-15): Task 1's verify command (`config_example_roundtrip`, `make check-doc-config`, `./scripts/check-key-shapes.sh`) passed before Task 2 started.

## Price rows

None. `66-SEED-PROBE.md` `## Prices (owner-attested, D-08)` reads "None supplied on 2026-12-10" (owner ruling item 3, "approve recommendations"). No price figure appears in `config.example.yml`, `tests/fixtures/config/config.example.full.yml` (untouched), the pricing guide or any crate. `git diff --stat 303ad63 HEAD -- crates/` lists only `crates/paladin-llm/CHANGELOG.md`. The three seeded pro ids stay unpriced: refused at Treasurer admission under an allowance ceiling (`422 model_unpriced`) and `cost: None` when an adapter is called directly. The docs never say the adapter fails closed on pricing.

## Docs and registers

- `docs/src/user-guides/switching-providers.md`, `## OpenAI Responses wire`: the "before the probe has run" intro is replaced by what the probe did and did not measure. Updated: P-15 repeats the chat 404 for all three ids and the owner kept all four ids; both 404 phrases kept although only `not a chat model` appeared on 2026-12-10; the 1800 s timeout kept without long-call evidence (longest call 30.3 s, long streamed calls 5.0 to 7.5 s on 24 to 44 output tokens); P-14 not run so the "may already have been billed" wording stays, owner-accepted unverified; the `gpt-5.2-pro` failed stream (P-04, one call); cache-write placement unverified (0 on every row); usage on `incomplete`; every message's text returned, no phase filter (P-12); no price row anywhere; default `max_tokens` 1000 an open Phase 67 question (P-04, P-18); unprofiled Responses ids send no `temperature` or `top_p` (P-08); all three summary levels, the unprovoked organisation refusal, the 32 MiB line cap kept against a largest observed line of 4,806 bytes, image input and both structured formats (P-06, P-09, P-10, P-11). Footnote [k] no longer says an owner-attested figure "is recorded yet" for the window and maximum output; it says the owner left both unset.
- `docs/src/user-guides/reasoning-effort.md`: the "no summary level can be set yet" paragraph is replaced by the P-09 result (all three load, text returned for `concise` on three ids, `detailed` on `gpt-5.2-pro` only, `auto` on none, on one trivial prompt); the timeout line says the 1800 s was kept without long-call evidence.
- `MIGRATION.md`: new 12.1 row M-B-71 (profiled pro rows, the sampling mask, the three summary levels, the kept values); M-B-67 stops saying the pro ids are unprofiled and that price rows "follow from the dated probe"; M-B-70 records that image input answered 200 on all three ids (P-11); 12.5 and the 12.8 upgrade checklist step 22 say all three levels load and that the example now shows `reasoning_summary`.
- `CHANGELOG.md` and `crates/paladin-llm/CHANGELOG.md`: the Responses-wire entries are corrected, and a new `paladin-llm` entry records the three seeded rows (UTC 22:18:56Z, commit `4b6daf44`, 105 calls), citing `66-SEED-PROBE.md` and 2026-12-10.
- Labels kept because they stay true: timeout and line cap "unmeasured" (no long-call evidence), cache-write placement, the organisation-verification refusal shape and P-14 billing, each "owner-accepted unverified".

## Operator-gated requirements

- **RESP-09: not complete (operator-gated, price half).** Complete: the dated, owner-run live probe under a 105-call ceiling (2026-12-10, `66-SEED-PROBE.md`) and the three pro-tier model rows seeded from it (plans 66-13 to 66-15). Open: the price rows. REQUIREMENTS.md words RESP-09 as "pro-tier model rows and price rows are seeded from it", and the owner supplied no price, so no row exists. It closes when the owner either supplies dated, sourced prices (written as copy-paste rows, never compiled in) or rules that fail-closed-until-the-operator-adds-a-row satisfies the requirement. No other action is outstanding.
- **RESP-08's configuration opt-in (SC4): closed by owner ruling item 2 (2026-12-10).** All three levels (`auto`, `concise`, `detailed`) load from `llm.openai.models.<id>.reasoning_summary` and reach the wire, buffered and streamed (plan 66-15, `a_yaml_summary_level_loads_and_reaches_the_wire`). RESP-08 was already marked complete by 66-15.

## Gates

All run from `/home/user/paladin-dev-env` on the final tree (HEAD `717dd3d`), bash timeout 600 s.

| Gate | Exit |
|------|------|
| `cargo fmt --all --check` | 0 |
| `cargo clippy --workspace --all-targets -- -D warnings` | 0 |
| `cargo clippy --workspace --all-targets --all-features -- -D warnings` | 0 |
| `cargo clippy -p paladin-llm --all-targets --no-default-features --features deepseek -- -D warnings` | 0 |
| `cargo test --workspace` | 0 (8,200 passed, 0 failed) |
| `cargo test -p paladin-llm --all-features --lib` | 0 (1,830 passed) |
| `cargo test -p paladin-ai --test config_example_roundtrip` | 0 (16 passed) |
| `cargo test -p paladin-llm --all-features --lib registry::switching_page_tests` / `registry::reasoning_page_tests` | 0 (15 and 15 passed) |
| `make check-doc-config` | 0 (162 blocks, 0 failed) |
| `make check-doc-models` | 0 (0 deprecated literals) |
| `make check-changelogs` | 0 (11 crates) |
| `./scripts/check-migration-allowlist.sh` | 0 |
| `make api-surface` | 0 (4,331 items, unchanged) |
| `./scripts/check-semver.sh --package paladin-llm` | 0 (222 pass, 0 failures) |
| `./scripts/check-semver.sh --package paladin-ports` | 0 (220 pass, 0 failures) |
| `./scripts/check-key-shapes.sh` | 0 (0 shapes) |
| `make check-gates` | 0 |
| `make test-shell-guards` | 0 |
| **`make security`** | **2 (FAIL): `cargo audit` reports 5 vulnerabilities; `make deny` fails its advisories check on the same five** |

`make security` failure: `RUSTSEC-2026-0665`, `-0666`, `-0667`, `-0668` and `-0669` against `lettre` 0.11.24 (published 2026-12-09, "upgrade to >=0.11.26"), an optional dependency of `paladin-notifications` (feature `email`). Phase 66 changed no `Cargo.lock` or manifest, so the phase did not cause it. It was not fixed, allow-listed or worked around, per the plan's Task 3 instruction; it is logged as item 2 in `deferred-items.md`. The fix is a lockfile bump (`cargo update -p lettre`), the same shape as `fix(64-04)` (`65d8252`). `make deny`'s `bans`, `licenses` and `sources` checks are ok. Because this gate is a plan acceptance criterion, a gap-closure plan is needed before the phase is sealed (`/gsd-plan-phase 66 --gaps`, or a one-line lockfile fix under a dependency phase).

Not run: `mdbook` and `cargo-llvm-cov` are not installed here. Observation: during `cargo test --workspace` the agent proxy refused three connections to `api.openai.com:443` (HTTP 403, network policy). All tests still passed. This plan changed no code, so it did not introduce them; which pre-existing test makes them was not traced.

## Manual credential review

Result: pass, no finding. Files read: `crates/paladin-llm/src/openai/http.rs`, `openai/responses/{mod,parse,request,stream}.rs`, and the Responses vision path in `openai/vision.rs`.

- Redact before truncate: every vendor-text path goes through `redaction::diagnostic_excerpt(body, api_key)`, which redacts and only then bounds (`redaction.rs:255-258`). Seen at `responses/mod.rs:130, 314`, `parse.rs:226, 249, 350, 357`, `stream.rs:212, 273, 288` and `http.rs:100` (the redirect excerpt). Tests `a_failed_detail_never_carries_the_api_key` and the 503 test assert `sk-test-key` is absent from a `PostSendFailure` detail.
- No key or URL in any message or log: the one `log::warn!` on this wire (`responses/mod.rs:72`) interpolates the model id and the default timeout only. Transport errors are built with `reqwest::Error::without_url()` (`responses/mod.rs:51, 118, 211`), and a mockito test asserts `error.to_string()` does not contain the server URL. No `println!`, `eprintln!` or `dbg!` in the reviewed files.
- No redirect followed on the credentialed client: the one `reqwest::Client` is built with `redirect::Policy::none()` (`openai/adapter.rs:621`); the Responses text path (`authed_post(&adapter.client, ...)`), the stream and the vision path (`responses::send_buffered`, `vision.rs:478`) all use it. `openai_client_refuses_to_follow_a_redirect` covers the 3xx case.
- Not a finding but worth stating: CodeQL is advisory-only and no taint analysis gates a merge, so this hand review is the control for these files, as `security.instructions.md` says.

## Coverage

Pending CI. The `coverage` job's workspace line-coverage figure (82 % floor, ADR-0006) is not available locally: `cargo-llvm-cov` is not installed, and CI has not run on this phase branch in this session.

## Requirement status

| ID | Status | Reason |
|----|--------|--------|
| PROV-05 | Complete | `generate` and `generate_stream` on a pro id over `/responses` through the existing adapter (66-05, 66-10, 66-11); the probe confirmed all three ids answer the wire. No live call went through the adapter itself: the probe used the raw wire, and the adapter is proven against scripted vendors and the shared conformance suite |
| RESP-01 | Complete | Operator `wire` override and built-in list (66-04, 66-05), `wire: chat` escape hatch (66-08), 42 chat request bodies pinned byte-identical (66-02) |
| RESP-02 | Complete | Already marked by 66-10 |
| RESP-03 | Complete | Already marked by 66-11 |
| RESP-04 | Complete | Settled once on `completed`, `incomplete` and `failed`, buffered and streamed (66-03, 66-07, 66-10), proven in conformance (66-11) and at the pricing layer (66-09); the last open items were ruled (usage on `incomplete` confirmed by P-04, absent usage on `completed` kept unflagged) |
| RESP-05 | Complete | Already marked by 66-15 (timeout kept, never re-sent) |
| RESP-06 | Complete | Already marked by 66-08 |
| RESP-07 | Complete | Vision on `/responses` (66-08) with a billed refusal test (66-11); structured `response_format` as a flat `text.format` (66-06, conformance case, P-10 answered 200 for both formats). The streamed request shares `request::build`; no test sets a `response_format` on a stream |
| RESP-08 | Complete | Already marked by 66-15 |
| RESP-09 | **Pending** | Probe and model rows delivered; no price row exists (owner supplied none); see Operator-gated requirements |
| RESP-10 | Complete | Already marked by 66-12; its docs are brought to the post-probe state here |

## Deviations from Plan

**1. [Plan vs ruling] Task 1 writes no price rows.** The plan's Task 1 expects dated copy-paste rows and a fixture mirror when prices exist, and an empty diff when they do not. The owner supplied none (ruling 3), so no row, no price string and no fixture change were written. The plan's "no rows, no change" branch would have left `config.example.yml` and the pricing guide silent; the run instructions asked for the fact to be recorded, so a short note was added to each (commit `69e543a`) and the SUMMARY records it. `tests/fixtures/config/config.example.full.yml` is unchanged.

**2. [Rule 1 - Bug] Pre-probe sentences made false by plans 66-14 and 66-15 were corrected in Task 2.** Stale statements included the "before the probe has run" intro, "the four pro ids carry no price row ... dated rows are added after the probe", "no summary level can be set from configuration yet", M-B-67's "no seeded profile before the Phase 66 probe", and M-B-70's "whether a pro model accepts images is unmeasured" (P-11 answered 200). Files: `switching-providers.md`, `reasoning-effort.md`, `MIGRATION.md`, both CHANGELOGs, `configuration.md`. Commit `5d40071`.

**3. [Scope boundary] `make security` fails and was not fixed.** See Gates. Logged in `deferred-items.md`, commit `717dd3d`. The plan says to stop and return a checkpoint for a failing gate; the remaining gates were run first, read-only, so the checkpoint carries the full picture.

**4. P-14 wording.** Ruling 12 keeps "possibly billed"; the docs label it owner-accepted unverified and say P-14 was not run. No `66-SEED-PROBE.md` edit was made.

## Known Stubs

None. No placeholder text beyond the existing, owner-kept UNMEASURED labels on the 1800 s timeout and the 32 MiB line cap, which the docs now explain.

## Threat Flags

None. T-66-55: no price was written. T-66-56: every post-probe statement cites `66-SEED-PROBE.md` and its date, and unverified labels were kept. T-66-57: `make check-gates` (includes `check-key-shapes`) passes and the manual credential review is recorded above. T-66-SC: no package installed; `make security` did flag the five `lettre` advisories, which is the gate working as designed.

## Self-Check: PASSED

Commits `69e543a`, `5d40071` and `717dd3d` exist; every file under key-files was modified in them; `grep -c '^## Operator-gated requirements$'` on this file prints 1. The plan's own acceptance criterion "every command in the verify line exits 0" is NOT met (`make security`), as stated under Gates.

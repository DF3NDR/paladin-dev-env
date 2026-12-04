---
phase: 60-rmcp-3-migration
plan: 01
subsystem: arsenal-mcp-client
tags: [rmcp, mcp, streamable-http, advisory-register, cargo-audit, cargo-deny, sec-07, sec-08]

requires:
  - phase: 59-owner-decisions-gate-repair
    provides: GATE-06 advisory register guard (scripts/check-advisory-register.sh) and its harness
provides:
  - rmcp 3.12.1 in Cargo.lock on the caret requirement "3.12" (floor 3.12.0), auth feature off
  - MCPClient on rmcp 3 (ClientConfig, ServerPeerInfo)
  - SEC-08 handshake-path proof that an endless application/json body is cut at 16 MiB
  - register of 21 rows with the two rmcp rows retired from all three mirrored files
  - guard harness retargeted onto long-lived lopdf/quick-xml rows
affects: [60-02, 60-03, 60-04, phase-63, phase-64]

tech-stack:
  added: [rmcp 3.12.1 (replaces 2.1.0), process-wrap 11, sha2 0.11, digest 0.11, jiff 1.1, syn 3]
  patterns:
    - "caret requirement for rmcp per ADR-0066 instead of an exact pin"
    - "hand-rolled axum hostile-server fixtures (endless body) beside the rmcp-built fixture"
    - "guard harness anchored on rows retired last, not on the rows a phase is about to delete"

key-files:
  created: []
  modified:
    - Cargo.toml
    - Cargo.lock
    - src/infrastructure/adapters/arsenal/mcp_protocol.rs
    - tests/integration/mcp_streamable_http_test.rs
    - tests/integration/mcp_stdio_test.rs
    - tests/unit/mcp_protocol_test.rs
    - examples/arsenal_streamable_http_tools.rs
    - SECURITY-EXCEPTIONS.md
    - deny.toml
    - .cargo/audit.toml
    - tests/scripts/check-advisory-register_test.sh

key-decisions:
  - "D-01 honoured: both rmcp entries read version = \"3.12\" with default-features = false and unchanged feature arrays; lock resolved 3.12.1"
  - "D-02 honoured: the rmcp auth feature is off and oauth2 is absent from Cargo.lock"
  - "D-04 honoured: no new guard script; scripts/ is untouched in the task commit"
  - "D-05 honoured: crates/paladin-llm/Cargo.toml untouched (fastembed =7.1.0, ort =2.0.0-rc.13)"
  - "The two rmcp rows were deleted, never re-dated; harness retargeted to RUSTSEC-2026-0187 (lopdf) and -0194 (quick-xml)"

patterns-established:
  - "One-commit rule for lock move plus register-row deletion (GATE-06 clause 4)"

requirements-completed: [SEC-07]  # SEC-08 has its first proof here (handshake path); plan 60-02 closes the remaining edges

coverage:
  - id: D1
    description: "rmcp resolves at 3.12.x on the caret requirement with auth off and no oauth2 in the lock"
    requirement: "SEC-07"
    verification:
      - kind: other
        ref: "cargo tree -e features -i rmcp --all-features (rooted at rmcp v3.12.1, 0 auth features); grep -c 'name = \"oauth2\"' Cargo.lock = 0"
        status: pass
    human_judgment: false
  - id: D2
    description: "Workspace builds and lints clean on rmcp 3.12.1 with the deprecated names renamed and no allow(deprecated)"
    requirement: "SEC-07"
    verification:
      - kind: other
        ref: "cargo check --workspace --all-features --all-targets; cargo clippy --workspace --all-targets --all-features -- -D warnings"
        status: pass
    human_judgment: false
  - id: D3
    description: "An endless application/json initialize body is cut off at 16 MiB (ProtocolError naming the cap; server wrote under 64 MiB)"
    requirement: "SEC-08"
    verification:
      - kind: integration
        ref: "tests/integration/mcp_streamable_http_test.rs#streamable_http_endless_initialize_body_is_cut_at_bound"
        status: pass
    human_judgment: false
  - id: D4
    description: "RUSTSEC-2026-0457 and -0462 retired from SECURITY-EXCEPTIONS.md, deny.toml and .cargo/audit.toml in the lock-move commit; gates green"
    requirement: "SEC-07"
    verification:
      - kind: other
        ref: "make check-advisory-register (21 rows, 21 deny.toml, 12 audit.toml); make check-gates; make test-shell-guards; make security"
        status: pass
    human_judgment: false
  - id: D5
    description: "Guard harness retargeted onto long-lived rows, keeps the exact-floor adjacency case, 27 assertions"
    requirement: "SEC-07"
    verification:
      - kind: other
        ref: "bash tests/scripts/check-advisory-register_test.sh (27 assertion(s) passed)"
        status: pass
    human_judgment: false

duration: 42min
completed: 2026-12-04
status: complete
---

# Phase 60 Plan 01: Atomic rmcp 3.12 move, register retirement and SEC-08 proof Summary

**rmcp moved from the exact `=2.1.0` pin to the caret `"3.12"` (lock 3.12.1, `auth` off), the RUSTSEC-2026-0457 and -0462 exception rows deleted from all three mirrored files in the same commit, and a hostile endless-body MCP server shown to be cut off at the 16 MiB response cap.**

Task commit: 311de5b7d5ea241fb4a4c4c815e7fd701a00ef50

Resolved rmcp version: **3.12.1** (`cargo update -p rmcp` locked 15 packages: rmcp 2.1.0 to 3.12.1, process-wrap 9.1.0 to 11.0.0, nix 0.31.3 to 0.32.0, cfg_aliases 0.2.1 to 0.2.2, plus 11 added: sha2 0.11.3, digest 0.11.3, block-buffer 0.12.1, crypto-common 0.2.2, const-oid 0.10.3, hybrid-array 0.4.15, jiff 1.1.0, jiff-core 1.1.0, jiff-static 1.1.0, syn 3.0.10, unicode-general-category 1.1.0).

## Performance

- **Duration:** about 42 min (cold build of the workspace dominated: first `cargo check` 3m59s)
- **Tasks:** 1 of 1 (tracer task; autonomous, no checkpoint)
- **Files modified:** 11 (all in the single atomic task commit; `make api-surface` showed no diff, so `.project/current-exports.txt` was not touched)

## RED evidence

Run on the unchanged tree (rmcp 2.1.0), before any manifest or lock edit, with
`cargo test -p paladin-ai --test lib -- integration::mcp_streamable_http_test::streamable_http_endless_initialize_body_is_cut_at_bound --test-threads=1`.
The test compiled and failed on an assertion, not on a compile error:

```
test integration::mcp_streamable_http_test::streamable_http_endless_initialize_body_is_cut_at_bound ... FAILED

thread '...streamable_http_endless_initialize_body_is_cut_at_bound' panicked at tests/integration/mcp_streamable_http_test.rs:490:50:
expected the error to name the response cap `exceeded the maximum size of 16777216 bytes`, got: MCP handshake failed: connection closed: initialize response

test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 748 filtered out; finished in 3.04s
```

The error-text assertion runs before the byte-count assertion, so the 268435456-byte (256 MiB) server write that 60-RESEARCH.md measured on 2.1.0 was not printed by this run; the failure shown is the "no cap, connection closed instead" shape that research predicted. The same test passes on rmcp 3.12.1 (19 passed, 0 failed, 1 ignored for `integration::mcp_`).

## Accomplishments

- rmcp on the caret requirement in both dependency tables, Cargo.lock holding exactly one rmcp package at 3.12.1, `cargo tree -e features -i rmcp --all-features` rooted at `rmcp v3.12.1` with zero `auth` features, zero `oauth2` packages in the lock.
- Nine compile-fix sites done with the new names and no `#[allow(deprecated)]`: `ClientInfo` to `ClientConfig`, `InitializeResult` to `ServerPeerInfo`, `ServerInfo` to `ServerConfig`, `call_tool` returns `CallToolResponse`, every `server_info` reader goes through `.as_ref()`.
- `MCPClient::server_capabilities()` now returns `Option<Arc<rmcp::model::ServerPeerInfo>>`; `make api-surface` reports the surface unchanged (4331 items) because `MCPClient` is `#[doc(hidden)]`.
- SEC-08 handshake-path test `streamable_http_endless_initialize_body_is_cut_at_bound` with the `EndlessFixtureState`, `endless_json_body`, `handle_endless_body_request` and `spawn_endless_body_fixture_server` helpers and the four constants the plan names.
- Register at 21 rows: `make check-advisory-register` prints `21 register row(s) checked against 21 deny.toml and 12 .cargo/audit.toml ignore entries; all clauses satisfied.`
- Harness: 27 assertions pass on the unchanged tree (proven before the lock moved) and after; `patched-lopdf` keeps the exact-floor adjacency case (lopdf 0.42.0 against patched `>= 0.42.0` fires `CLAUSE4_PATCHED`), the reversed-lock-order cases still pass, and the file has no reference to the retired rows or `set_lock rmcp`.

## Verification run (all before the task commit)

- `cargo fmt --all --check`: pass
- `cargo check --workspace --all-features --all-targets`: pass
- `cargo clippy --workspace --all-targets --all-features -- -D warnings`: pass
- `cargo test -p paladin-ai --test lib -- integration::mcp_ --test-threads=1`: 19 passed, 1 ignored (live-network test)
- `cargo test -p paladin-ai --test unit mcp_protocol`: 4 passed; `--lib arsenal::`: 60 passed; `--doc mcp_`: 13 passed
- `cargo test --workspace`: exit 0
- `bash tests/scripts/check-advisory-register_test.sh`: 27 passed
- `make check-gates`, `make test-shell-guards` (88 assertions), `make security` (cargo-audit and cargo-deny: advisories ok, bans ok, licenses ok, sources ok), `make api-surface`: all exit 0
- D-05: `crates/paladin-llm/Cargo.toml` still holds `"=7.1.0"` and `"=2.0.0-rc.13"` once each
- Commit structure: the task commit holds all 11 files; its parent still locks rmcp 2.1.0 and still carries the RUSTSEC-2026-0462 ignore in `deny.toml`; no file under `scripts/` changed in it
- Not run locally: the MSRV 1.88 compile (rustc 1.88 is not installed); the CI `msrv` job is the proof, as the plan states.

## Task Commits

1. **Task 1: Atomic rmcp 3.12 lock move, register retirement and harness retarget** - `311de5b7d5ea241fb4a4c4c815e7fd701a00ef50` (fix)

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 1 - Bug] Collapsible nested `if let` in the example failed `clippy -D warnings`**
- **Found during:** Task 1, step 6 (clippy gate)
- **Issue:** The plan asked for the name and version to print "only inside `if let Some(info) = caps.server_info.as_ref()`"; written as a nested `if let` inside `if let Some(caps) = ...`, clippy's `collapsible_if` rejected it.
- **Fix:** Collapsed into one let-chain (`if let Some(caps) = ... && let Some(info) = caps.server_info.as_ref()`), still no unwrap or expect. Let-chains are stable at the 1.88 MSRV in the 2024 edition.
- **Files modified:** examples/arsenal_streamable_http_tools.rs
- **Commit:** 311de5b7d5ea241fb4a4c4c815e7fd701a00ef50

### Notes (not deviations)

- The dated count note in SECURITY-EXCEPTIONS.md is dated 2026-12-04, the execution date at commit time (the session crossed midnight UTC during the gates; the plan asks for the execution date).
- `cargo-audit` and `cargo-deny` were not installed; the plan precondition's commands (`cargo install cargo-audit --locked`, `cargo install cargo-deny --locked`) were run (cargo-audit 0.23.0, cargo-deny 0.22.3).
- Stale comments that still cite `rmcp-2.1.0` source in `tests/integration/mcp_streamable_http_test.rs` (the `with_arguments` remarks near the `extract_echo_message` doc and in the malformed-fixture handler) were left as they are: they are historical statements outside the plan's enumerated edits, and the plan marks only the lines 231-236 comment as now false. `.github/workflows/ci.yml:367-372` (MSRV rationale) was not in the plan's 11 files and is untouched; SEC-10 rewrites it later.

## Authentication gates

None.

## Known Stubs

None. No placeholder values, empty-data wiring or TODO text were introduced.

## Threat Flags

None. The new test fixture binds `127.0.0.1:0` only inside the test process; no new endpoint, auth path or trust-boundary schema change ships.

## Self-Check: PASSED

- FOUND: all 11 files from the task commit (`git diff-tree` lists them)
- FOUND: commit 311de5b7d5ea241fb4a4c4c815e7fd701a00ef50 on branch claude/inspiring-rubin-pf3kvg
- FOUND: parent of the task commit holds rmcp 2.1.0 and the RUSTSEC-2026-0462 ignore line

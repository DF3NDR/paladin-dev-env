---
phase: 61-durable-runtime-correctness
plan: 01
subsystem: storage
tags: [run-repository, atomic-write, compare-and-set, postgres, sqlite, semver-break, FIXES-07]

requires:
  - phase: 57
    provides: "57-REVIEW CR-01 finding: a run's outcome is lost when the second of two terminal writes fails"
provides:
  - "RunRepositoryPort::transition_with_outcome, a required atomic status-plus-outcome compare-and-set"
  - "Seven contract clauses pinning atomicity, run on in-memory, SQLite and PostgreSQL"
  - "Atomic implementations in all three run repositories; forwarding on every other implementor"
  - "Registered deliberate break (MIGRATION 12.2 row, allowlist entry, crate-wide lint allow)"
  - "paladin-web legacy terminal-row read test (D-05)"
affects: [61-04 worker move onto the atomic method, 61-07 worker end-to-end proof, 61-08 CHANGELOG entries and release-phase allow retirement]

tech-stack:
  added: []
  patterns:
    - "Single-statement UPDATE with run_id and expected status in the WHERE as the atomic compare-and-set"
    - "Contract clause per behaviour, one tokio::test wrapper per adapter"

key-files:
  created: []
  modified:
    - crates/paladin-storage/src/run/contract_tests.rs
    - crates/paladin-ports/src/output/run_repository_port.rs
    - crates/paladin-storage/src/run/in_memory.rs
    - crates/paladin-storage/src/run/sqlite.rs
    - crates/paladin-storage/src/run/postgres.rs
    - src/application/services/run/webhook/tests.rs
    - src/application/services/run/worker_tests.rs
    - src/application/services/run/submission.rs
    - src/application/services/run/cancel.rs
    - crates/paladin-web/src/run_controller.rs
    - crates/paladin-web/src/thread_controller.rs
    - MIGRATION.md
    - .cargo/semver-checks-allowlist.toml
    - crates/paladin-ports/Cargo.toml

key-decisions:
  - "transition_with_outcome is a required trait method with no default body: a default of two writes would keep the outcome-loss defect for any third-party repository (D-01)"
  - "record_outcome and update_status keep their signatures; record_outcome gets a rustdoc note, not #[deprecated]"
  - "The paladin-ports semver break is allowed crate-wide (trait_method_added) until the 0.12.0 baseline re-pin; plan 61-08 lists the retirement"

patterns-established:
  - "Atomic terminal write: SQL UPDATE ... WHERE run_id = ? AND status = ? with zero-rows disambiguated by current_status (NotFound vs IllegalTransition)"

requirements-completed: [FIXES-07]

duration: 1 session plus one checkpoint resume
completed: 2026-12-04
status: complete
---

# Phase 61 Plan 01: Atomic transition_with_outcome Summary

**Required `RunRepositoryPort::transition_with_outcome` applies a run's status, timestamp and all four outcome fields in one atomic step on in-memory, SQLite and PostgreSQL, pinned by seven contract clauses that were red first and proven green on a live PostgreSQL 16 server.**

## Task commit

Task commit: 74beeeb78018c20945773d6daa755e98c5c871e0 (`feat(61-01): add atomic RunRepositoryPort::transition_with_outcome`, 14 files, +952)

Task 2 commit: 23add4ea4b695bda415b3c24be0fa2ae550311a9 (`test(61-01): pin legacy terminal rows and document the atomic terminal write`)

## What was built

- Port: `transition_with_outcome(run_id, from, to, at, outcome)` declared right after `record_outcome`, no default body, with rustdoc covering atomicity, errors, the implementor contract, the legacy-row note (D-05: pre-fix Completed/Failed rows with no outcome are unrecoverable and read back with every outcome field None) and a compiled `?` example.
- Adapters: in-memory does lookup, status check, `try_transition` check and all assignments inside one write-lock section. SQLite and PostgreSQL encode `output`/`halt_reason` first, then issue one `QueryBuilder` UPDATE (every value through `push_bind`) with `WHERE run_id = ? AND status = ?`; zero rows is NotFound or IllegalTransition via `current_status`.
- Contract clauses: writes-together, status-mismatch-changes-nothing, illegal-edge, unknown-run-not-found, terminal-keeps-first-outcome, concurrent-exactly-one-winner, legacy-terminal-row-reads-back; each with a wrapper on all three adapters.
- Implementors: all other `RunRepositoryPort` implementors (webhook, worker, submission, cancel test doubles; paladin-web `MockRepository` and `MockRunRepository`) implement or forward the method. The worker keeps its two-write sequence until plan 61-04.
- Break register (D-17, same commit): MIGRATION.md 12.2 `Y` row for `paladin-ports | RunRepositoryPort` (FIXES-07), the mirrored `trait_method_added` allowlist entry, and the crate-wide lint allow in `crates/paladin-ports/Cargo.toml`.
- Task 2: `run_response_for_a_legacy_terminal_row_without_an_outcome_serialises` in `crates/paladin-web/src/run_controller.rs`. It is a characterisation test of existing behaviour (D-05), so its first run was green by design, not forced red. The `record_outcome` rustdoc note pointing at `transition_with_outcome` was already in the Task 1 commit; verified, not re-added.

## RED evidence (D-03)

Captured before the port method existed, with `cargo test --offline -p paladin-storage --features sqlite,postgres --lib run::`. The lib-test target failed to compile with 8 errors, all E0599 on the new clauses (contract_tests.rs lines 850, 903, 941, 971, 994, 1013, 1043, 1053). Representative output:

```
   Compiling paladin-storage v0.11.1 (/home/user/paladin-dev-env/crates/paladin-storage)
error[E0599]: no method named `transition_with_outcome` found for reference `&dyn paladin_ports::output::run_repository_port::RunRepositoryPort` in the current scope
   --> crates/paladin-storage/src/run/contract_tests.rs:850:14
    |
850 |         port.transition_with_outcome(&run.run_id, RunStatus::Running, to, at, outcome.clone())
    |              ^^^^^^^^^^^^^^^^^^^^^^^ method not found in `&dyn paladin_ports::output::run_repository_port::RunRepositoryPort`
...
For more information about this error, try `rustc --explain E0599`.
error: could not compile `paladin-storage` (lib test) due to 8 previous errors
```

Full output: /tmp/claude-0/s/785406037508/scratchpad/red.txt

## Postgres proof

Proven locally on a live server. A throwaway PostgreSQL 16 cluster (`initdb` as the `postgres` OS user, port 5433, role `paladin`, database `paladin_run_test`) ran:

`STORAGE_POSTGRES_TEST_URL=postgres://paladin:paladin@127.0.0.1:5433/paladin_run_test cargo test --offline -p paladin-storage --features sqlite,postgres --lib run::postgres -- --nocapture`

Result: `test result: ok. 47 passed; 0 failed; 0 ignored; 0 measured; 666 filtered out`. `grep -c 'SKIP: postgres-test'` over the output printed 0. All seven `transition_with_outcome_*` / `concurrent_terminal_transitions_have_exactly_one_winner` / `legacy_terminal_row_without_an_outcome_reads_back` clauses passed on PostgreSQL. The cluster was stopped and its data directory deleted; no PostgreSQL files exist in the repository.

The data directory lived under `/tmp/paladin-pg-61-01` rather than the session scratchpad: the scratchpad's parent directories are mode 700 owned by root, so the `postgres` OS user (initdb refuses root) cannot traverse into it, and loosening those permissions was not warranted.

The CI `Postgres Storage` job remains the standing regression gate for these clauses.

## Verification

- `cargo test -p paladin-storage --features sqlite,postgres --lib run::`: 145 passed (Postgres wrappers skip without a server); with a server, 47 Postgres tests passed.
- `cargo test -p paladin-ports`, `--doc`: pass. `cargo test --workspace --no-run`: compiles.
- `cargo test -p paladin-ai --lib --features web-server -- application::services::run::`: 276 passed. `cargo test -p paladin-web --lib`: 333 passed before and 334 after Task 2.
- `./scripts/check-migration-allowlist.sh`, workspace `clippy -D warnings`, `cargo fmt --all --check`, `make api-surface`: clean (Task 1).
- Task 2: paladin-web clippy `-D warnings` and fmt clean.
- Not run locally: `cargo semver-checks` and the facade-level semver check (plan assumption A2); CI's `Semver Checks` job is the check, recorded for plan 61-08.

## Deviations from Plan

None. The plan was executed as written. Two notes, neither a deviation: the Postgres data directory location above, and the `record_outcome` rustdoc note having landed in Task 1.

## Threat Flags

None. The new UPDATE statements bind every value (T-61-02); adapters do not log outcome text (T-61-03). T-61-04 (crate-wide allow) is mirrored by the allowlist entry and left for retirement at the 0.12.0 re-pin.

## Known Stubs

None.

## Issues Encountered

None blocking. A defunct (zombie) `postgres` process entry remains after the cluster shutdown; no live Postgres process or cluster exists.

## Self-Check: PASSED

- Commits 74beeeb and 23add4e exist in `git log`.
- `crates/paladin-web/src/run_controller.rs` contains the new test; the CHANGELOGs of paladin-ports and paladin-storage are untouched by this plan.

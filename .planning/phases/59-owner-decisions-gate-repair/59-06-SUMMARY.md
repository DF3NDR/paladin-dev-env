---
phase: 59-owner-decisions-gate-repair
plan: 06
subsystem: testing
tags: [bash, python, msrv, gate, version-strings, GATE-09]
requires: []
provides:
  - "scripts/check-version-strings.sh reads workspace.package.rust-version with tomllib and checks four MSRV classes (5 phrases, 6 manifests, 7 ci.yml msrv job, 8 toolchain floor)"
  - "Named failures MSRV_MISMATCH, MSRV_BELOW_FLOOR and MSRV_SOURCE_MISSING; each MSRV class is also covered by the existing CLASS_UNMATCHED never-vacuous rule"
  - "A Phase 63 raise of the MSRV to 1.94 now fails the gate while any of the three root Dockerfiles still pins rust:1.93"
affects: [phase-63-msrv-raise, check-gates, CI License & Dependency Policy job]
tech-stack:
  added: []
  patterns:
    - "Equality classes for claims, a floor class (numeric major.minor tuple compare) for build toolchains"
    - "Structural parsing (tomllib for manifests and rust-toolchain.toml, PyYAML for the ci.yml msrv job) so comments are never matched"
    - "Explicit anchored phrase list with bounded major.minor capture instead of a context regex"
key-files:
  created: []
  modified:
    - scripts/check-version-strings.sh
    - tests/scripts/check-version-strings_test.sh
key-decisions:
  - "The version token is bounded by (?<![\\d.]) before and (?!\\d|\\.\\d) after, so a sentence-ending period (`Rust 1.88.`) still matches while `1.88.0`, `0.1.88` and `1.880` do not"
  - "MSRV_MISMATCH and MSRV_BELOW_FLOOR findings print after the existing `found 'x', want 'y'` findings; the status line is MISMATCH if any of the old kind exists, otherwise the first MSRV finding kind"
  - "When the MSRV source is missing the four MSRV classes are not evaluated for CLASS_UNMATCHED; MSRV_SOURCE_MISSING already names the cause"
  - "A toolchain tag with no major.minor (rust:slim, rust:1-slim, channel = stable) is not a floor site"
requirements-completed: [GATE-09]
status: complete
duration: 35min
completed: 2026-12-02
---

# Phase 59 Plan 06: MSRV literal classes in the version-strings gate Summary

**`check-version-strings.sh` now holds every MSRV claim (manifests, the ci.yml msrv job, README/docs phrases) to `workspace.package.rust-version` and every build-toolchain image to a floor of at least that value, so the Phase 63 raise to 1.94 cannot leave a literal behind.**

## Tasks

| Task | Name | Commit |
|------|------|--------|
| 1 (tracer) | MSRV source and the README/docs phrase class end to end | 53be1cf |
| 2 | Manifest, CI msrv job and toolchain-floor classes | 98945b1 |

### Task 1: MSRV source and phrase class (tracer)

- The script reads `[workspace.package].rust-version` from the root `Cargo.toml` with tomllib. A missing, empty or non-`major.minor` value is `MSRV_SOURCE_MISSING`.
- Class 5 is an explicit list of anchored phrase patterns scanned over `README.md`, `examples/README.md` and every `docs/src/**/*.md` (the exempt migration guide stays exempt). Covered: the badge `rust-<v>%2B`, `Rust >= <v>` and `Rust ≥ <v>`, `Rust <v> or later`, `Install Rust <v>+`, `MSRV <v>`, `MSRV (Rust <v>)`, `Current MSRV: Rust <v>`, `**Rust**: <v> or later`, `**Rust Version**: <v>+`, the installation table row `| **Rust** | <v>.0 |` and `should print >= <v>.0`. On the real tree this matches 15 sites, all at 1.88.
- The header documents that `rustc 1.88.0 (...)` transcripts, `Rust 1.95 compiler improvements`, devcontainer prose, `VS Code 1.85+` and `async-trait = "0.1.88"` are not claims; the harness pins each as a green trap case.
- Red first, against the script before the change: 7 of 46 assertions failed (planted badge, docs phrase, `Rust ≥` line, `examples/README.md`, absent and empty rust-version, no phrase anywhere). All 46 passed after. The captured run is `task1-red.txt` in the session scratchpad.
- Tracer gate (auto mode): `bash tests/scripts/check-version-strings_test.sh && make check-version-strings` was re-run after the commit and passed, so expansion went ahead.

### Task 2: manifest, CI and floor classes

- Class 6: the root `[package]` and every `crates/*/Cargo.toml` `package.rust-version`. A string must equal the MSRV on major.minor; `rust-version.workspace = true` (dotted or inline table) is an agreeing site; no key (`crates/doc-examples`) is not a site. Real tree: 12 sites.
- Class 7: `.github/workflows/ci.yml` is loaded with PyYAML (the loader `check-workflow-triggers.sh` uses, in the same CI job) and only job id `msrv` is read: `name`, `env.RUSTUP_TOOLCHAIN`, each step `name` containing `Rust <v>`, each `dtolnay/rust-toolchain@<ref>` and any `with.key` of the form `msrv-<v>`. Other jobs on other toolchains are ignored. Real tree: 5 sites. A line number is recovered by searching the job's lines, since PyYAML carries none.
- Class 8: `FROM rust:<v>[-...]` in `Dockerfile*` and `.devcontainer/Dockerfile*`, and `channel` in `rust-toolchain.toml`; each must be at least the MSRV as an integer tuple, else `MSRV_BELOW_FLOOR: <path>:<line>: <v> is below rust-version <msrv>`. Real tree: 6 sites (three root Dockerfiles at 1.93, two devcontainer images and the toolchain file at 1.97.x).
- Harness cases added: red for a member manifest literal, the CI pin, job name, `RUSTUP_TOOLCHAIN`, step name and cache key, a root Dockerfile, a devcontainer Dockerfile and `rust-toolchain.toml`; the Phase 63 scenario (MSRV 1.94 with the 1.93 image left behind); never-vacuous cases for classes 6, 7 (no file and no `msrv` job) and 8; green traps for `async-trait = "0.1.88"` and a `rustc 1.88.0` transcript, `rust:1.100-slim` against 1.94, an image exactly at the MSRV, `1.88.0` against 1.88, inherited `{ workspace = true }`, unversioned tags and other CI jobs.
- Red first: 14 of 67 assertions failed against the Task 1 script, 0 after. The captured run is `task2-red.txt` in the session scratchpad.
- Final verification: `bash tests/scripts/check-version-strings_test.sh` (67 of 67), `make check-version-strings`, `make check-gates` and `make test-shell-guards` (88 of 88 in the last harness) all exit 0 on the real tree at 1.88, with the Dockerfiles at 1.93 satisfying the floor.

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 2 - Missing critical functionality] Extra anchored phrases beyond the plan's list**
- **Found during:** Task 1
- **Issue:** The real tree states the MSRV in forms the plan's eight patterns do not match: `Current MSRV: Rust 1.88` (`stable-api.md`), `**Rust**: 1.88 or later` (`development-setup.md`), `**Rust Version**: 1.88+` (`battalion-benchmarks.md`), the installation table row `1.88.0` and `should print >= 1.88.0`. Left unchecked these would go stale at the Phase 63 raise, which is the failure this gate exists to prevent.
- **Fix:** Added five anchored patterns for those forms (listed above). Each matches on the real tree and has a fixture case.
- **Files modified:** `scripts/check-version-strings.sh`, `tests/scripts/check-version-strings_test.sh`
- **Commit:** 53be1cf

**2. [Rule 1 - Bug avoidance] Trailing-bound refinement**
- **Found during:** Task 1
- **Issue:** The plan's bound `(?![\d.])` would reject a claim that ends a sentence (`Rust 1.88.`), so a stale one would pass.
- **Fix:** The trailing bound is `(?!\d|\.\d)`: a period not followed by a digit is allowed; `1.88.0`, `0.1.88` and `1.880` are still not read as `1.88`.
- **Commit:** 53be1cf

**3. [Rule 3 - Blocking] Phrase class scans `docs/src/**/*.md` directly**
- **Issue:** The existing scan set carries every file under `docs/src` and `k8s` but not `examples/README.md`, which the plan lists.
- **Fix:** Class 5 builds its own file list (README.md, examples/README.md, docs/src markdown) and applies the same EXEMPT set. The existing four classes' scan set is unchanged.
- **Commit:** 53be1cf

**Total deviations:** 3, all within the plan's scope. No architectural change.

## Authentication gates

None.

## Verification not run

`shellcheck` is not installed in this container, so the changed shell files were not linted with it; both run clean under `bash` and the harness. `cargo-audit`, `cargo-deny`, `cargo-semver-checks` and `gitleaks` are also absent but are not part of this plan's verification. No Rust code changed, so the cargo test, fmt and clippy steps of the completion protocol do not apply.

## Known Stubs

None.

## Threat Flags

None. The change adds read-only checks and introduces no endpoint, auth path or file write. Threats T-59-14, T-59-15 and T-59-16 are mitigated as planned: equality classes with CLASS_UNMATCHED, the floor class over the Dockerfiles and `rust-toolchain.toml`, and anchored phrases with structural parsing plus the trap cases.

## Self-Check: PASSED

- `scripts/check-version-strings.sh` and `tests/scripts/check-version-strings_test.sh` exist and contain `MSRV_MISMATCH`, `MSRV_BELOW_FLOOR`, `MSRV_SOURCE_MISSING` and the `%2B` badge pattern.
- Commits `53be1cf` and `98945b1` are on `claude/inspiring-rubin-pf3kvg`.

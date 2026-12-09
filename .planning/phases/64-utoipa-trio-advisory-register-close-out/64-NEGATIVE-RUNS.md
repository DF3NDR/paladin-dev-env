# Phase 64 utoipa trio and advisory register close-out: Negative-Run Evidence Record

**Phase:** 64-utoipa-trio-advisory-register-close-out
**Plan:** 64-02
**Written:** 2026-12-08 (UTC)
**Base commit (`BASE_SHA`):** `18bc815f1b15e0cbee755f0d9496ffb50e1389aa`
**Tools:** cargo 1.97.1, cargo-audit 0.23.0, cargo-deny 0.22.3, python3 3.13.18.

Runs in this file used scratch copies under the session scratchpad; the repository was not edited by them.

---

### Run (a): D-04 comparison, planted type change

`a.json` is a byte copy of the committed `crates/paladin-web/openapi.json` at `BASE_SHA`. `b.json` is the same
document parsed with `python3 -I` and re-serialised with one schema property's `type` changed
(`components.schemas.AgentSpec.properties.id.type`: `string` to `integer`).

Command: `python3 -I 64-compare-spec.py a.json b.json` (exit 0; the script reports, it does not gate)

```
strict-equal (order-sensitive): False
equal ignoring oneOf/anyOf order: False
equal ignoring ALL key and array order (sorted-keys, arrays as-is): False
DIFF value /components/schemas/AgentSpec/properties/id/type string integer
```

Control: `python3 -I 64-compare-spec.py a.json a2.json` (`a2.json` is an identical copy; exit 0)

```
strict-equal (order-sensitive): True
equal ignoring oneOf/anyOf order: True
equal ignoring ALL key and array order (sorted-keys, arrays as-is): True
```

The comparison is red on a planted type change (`equal ignoring oneOf/anyOf order: False` plus a `DIFF value` line)
and green on identical copies, so a `True` on the real before/after pair is evidence, not a vacuous result.

---

### Run (b): register guard with the lock moved and the zip rows left behind

Tree: `BASE_SHA` with `64-trio.patch` applied (hashes equal to the reviewed ones in `64-SPEC-DIFF.md`), the six
zip rows still present in `SECURITY-EXCEPTIONS.md`, `deny.toml` and `.cargo/audit.toml`.

Command: `./scripts/check-advisory-register.sh` (exit 1)

```
FAIL: CLAUSE4_PATCHED: row RUSTSEC-2026-0367 crate zip locked ['9.4.1'] is inside patched/unaffected ['>= 9.0.0']; delete the row in the commit that moves the lock.
FAIL: CLAUSE4_PATCHED: row RUSTSEC-2026-0368 crate zip locked ['9.4.1'] is inside patched/unaffected ['>= 9.0.0']; delete the row in the commit that moves the lock.
FAIL: CLAUSE4_PATCHED: row RUSTSEC-2026-0369 crate zip locked ['9.4.1'] is inside patched/unaffected ['>= 9.0.0']; delete the row in the commit that moves the lock.
FAIL: CLAUSE4_PATCHED: row RUSTSEC-2026-0429 crate zip locked ['9.4.1'] is inside patched/unaffected ['>= 9.0.0']; delete the row in the commit that moves the lock.
FAIL: CLAUSE4_PATCHED: row RUSTSEC-2026-0545 crate zip locked ['9.4.1'] is inside patched/unaffected ['>= 9.0.0', '< 0.6.0']; delete the row in the commit that moves the lock.
FAIL: CLAUSE4_PATCHED: row RUSTSEC-2026-0548 crate zip locked ['9.4.1'] is inside patched/unaffected ['>= 9.0.5']; delete the row in the commit that moves the lock.
```

Six `CLAUSE4_PATCHED` lines, one per zip row, and exit 1. The six rows were deleted in the D-05 commit that moves the
lock; they were not re-dated or re-classed.

---

## Plan 64-04: unsound gate (D-13), red before green

**Plan:** 64-04
**Written:** 2026-12-09 (UTC)
**BUMP_SHA:** `bae2cdb` (Cargo.lock only; clears event-listener RUSTSEC-2026-0221, rustix RUSTSEC-2026-0486, scc RUSTSEC-2026-0205)
**GATE_SHA:** `e2557ac` (`.cargo/audit.toml` `[output] deny = ["unsound"]` + `quiet = false`; `deny.toml` `[advisories] unsound = "all"`)
**Tools:** cargo 1.97.1, cargo-audit 0.23.0, cargo-deny 0.22.3, advisory-db 1629 advisories (local clone, not fetched).

The two red runs were taken with the gate config in the working tree before GATE_SHA was committed, against the
pre-bump lock (`git show bae2cdb^:Cargo.lock`). Scratch copies lived in the session scratchpad and the scratch
tree was deleted afterwards.

### Run (c): unsound gate, cargo audit on the pre-bump lock

Scratch: `prebump.Cargo.lock` is `git show bae2cdb^:Cargo.lock`. Run from the repo root so `.cargo/audit.toml`
(with the new `[output]` table) is discovered.

Command: `cargo audit -n -f <scratch>/prebump.Cargo.lock` (exit 1)

```
Warning:   unsound   (event-listener 5.4.1, RUSTSEC-2026-0221)
Warning:   unsound   (rustix 1.1.4,         RUSTSEC-2026-0486)
Warning:   unsound   (scc 2.4.0,            RUSTSEC-2026-0205)
error: 3 denied warnings found!
```

Exit 1 with `3 denied warnings found`: the gate turns exactly the three unsound warnings into a failure. The
unmaintained notices and the yanked `pin-project-lite` printed in the same run stayed `Warning:` lines and were
not counted as denied.

### Run (d): unsound gate, cargo deny on a pre-bump export

Scratch: `git archive bae2cdb^ | tar -x -C <scratch>/prebump-tree`, then the edited `deny.toml` copied over
`<scratch>/prebump-tree/deny.toml` (so the tree is the pre-bump lock with the gate config).

Command: `cargo deny --manifest-path <scratch>/prebump-tree/Cargo.toml --locked check advisories` (exit 1;
`--locked` is the no-lock-rewrite option, the advisory database was the local clone)

```
error[unsound]: `Array::insert` violates exception safety if compare function panics, leading to potential Double-Free
error[unsound]: `event-listener` allows `!Send` tags to cross thread boundaries via `StackSlot`
error[unsound]: xattr functions mark unwritten bytes as initialized when given a zero-length buffer
warning[yanked]: detected yanked crate (try `cargo update -p pin-project-lite`)
advisories FAILED
```

Three `error[unsound]` diagnostics (scc, event-listener, rustix) and exit 1. The yanked crate stayed a
`warning[yanked]`, so the gate does not widen to the yanked class. The `advisory-not-detected` warnings in this
run are the existing ignore entries that this scratch tree could not match, unrelated to the gate.

### Run (e): unsound gate green on the gate tree

Tree: the working tree at GATE_SHA `e2557ac` (descendant of BUMP_SHA `bae2cdb`), `Cargo.lock` unchanged from
BUMP_SHA.

| Command | Exit | Key output |
|---------|------|------------|
| `cargo audit -n` | 0 | `warning: 9 allowed warnings found` (8 `unmaintained`, 1 `yanked`; 0 `unsound`) |
| `cargo deny check` | 0 | `advisories ok, bans ok, licenses ok, sources ok` |
| `make security` | 0 | `advisories ok, bans ok, licenses ok, sources ok` |
| `./scripts/check-advisory-register.sh` | 0 | `13 register row(s) checked against 13 deny.toml and 4 .cargo/audit.toml ignore entries; all clauses satisfied.` |
| `make check-workflow-suppressions` | 0 | `7 workflow file(s) scanned, 179 run step(s) examined, 1 cargo audit invocation(s) found; no inline advisory-ignore suppression detected.` |
| `bash tests/scripts/check-workflow-suppressions_test.sh` | 0 | `21 assertion(s) passed.` |
| `bash tests/scripts/check-advisory-register_test.sh` | 0 | `27 assertion(s) passed.` |

`git diff bae2cdb e2557ac --name-only -- .github/workflows` prints nothing, and
`git merge-base --is-ancestor bae2cdb e2557ac` exits 0, so no commit on the branch has the gate on while one of the
three unsound warnings is present.

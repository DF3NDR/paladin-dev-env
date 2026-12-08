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

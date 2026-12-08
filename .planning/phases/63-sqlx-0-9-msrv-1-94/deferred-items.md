# Phase 63 deferred items

## tests/scripts/check-migration-allowlist_test.sh fails 2 of 51 on the real tree (found in 63-03)

- Pre-existing: identical 2/51 failure on a clean export of 03a9053, before any 63-03 change.
- Cause: the two real-tree assertions still expect an empty MIGRATION 12.2 register and an empty
  semver allowlist ("live evidence ... both empty"). Phase 62-06 (commit 49abe51) registered 11
  deliberate-breaking rows in 12.2 and the allowlist, so the guard reports 22 pair lines.
- Effect: `make test-shell-guards` exits non-zero (it stops at the first failing file; every other
  tests/scripts/*_test.sh passes when run individually).
- Not fixed in 63-03: unrelated to sqlx or the MSRV, and 63-03 is one indivisible commit.

# Phase 69 deferred items

Out-of-scope discoveries logged by executors. Not fixed by the plan that found them.

## From 69-02

- **check-key-shapes red at HEAD (found 2026-12-16).** `scripts/check-key-shapes.sh` reports
  `KEY_SHAPE: .planning/phases/69-credential-config-hygiene/69-03-PLAN.md:146: aws-access-key-id`.
  Plan 69-03's committed text (phase planning commit 9e67b407) quotes the AWS documentation
  placeholder access-key id literally. Effect: `tests/scripts/check-key-shapes_test.sh` fails its
  real-tree assertion, so `make test-shell-guards` exits 1 and stops before the guards that sort
  after `check-key-shapes`; `make check-gates` would fail on the same line. Fix: reword that line in
  69-03-PLAN.md so it does not contain the literal (or add a reasoned allowlist entry), preferably
  before or inside plan 69-03.

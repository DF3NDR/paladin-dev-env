# Phase 64 OpenAPI spec diff review (SEC-13, D-01 to D-06)

**Phase:** 64-utoipa-trio-advisory-register-close-out
**Plan:** 64-02
**Written:** 2026-12-08 (UTC)
**Before commit:** 18bc815f1b15e0cbee755f0d9496ffb50e1389aa
**After commit:** 44193313a2cdf4af80628c743222de3c1db893f1

Tools: cargo 1.97.1 (c980f4866 2026-06-30), cargo-audit 0.23.0, cargo-deny 0.22.3, python3 3.13.18.

## Locked versions after `cargo update -p utoipa -p utoipa-axum -p utoipa-swagger-ui`

| Crate | Before | After |
|-------|--------|-------|
| utoipa | 5.5.0 | 6.0.0 |
| utoipa-gen | 5.5.0 | 6.0.1 |
| utoipa-axum | 0.2.0 | 0.3.0 |
| utoipa-swagger-ui | 9.0.2 | 10.0.2 |
| utoipa-swagger-ui-vendored | 0.1.2 | 0.2.0 |
| zip | 3.0.0 | 9.4.1 (one `zip` package in Cargo.lock) |

Also added: nix 0.31.4, typed-path 0.13.0. Removed: arbitrary 1.4.2, derive_arbitrary 1.4.2, rust-embed 8.11.0,
rust-embed-impl 8.11.0, rust-embed-utils 8.11.0. `cargo check -p paladin-web --all-targets` and
`cargo clippy -p paladin-web --all-targets -- -D warnings` exit 0 with zero Rust source edits (D-06).
`cargo test -p paladin-web --lib openapi` (12 passed), `cargo test -p paladin-web --test openapi_golden_v0_9`
(9 passed) and `git diff --exit-code -- crates/paladin-web/tests/fixtures/openapi-v0.9.0.json` (exit 0) all pass on the
regenerated tree.

## Reviewed file hashes

The change was measured in the working tree and saved as `64-trio.patch`; Task 3 re-applies the patch and must
reproduce these hashes before anything is committed.

```
sha256 crates/paladin-web/Cargo.toml    efff2f2011c494df064843a777a416877b501cab22558ea33ce90af478d5df0b
sha256 Cargo.lock                       a0da701fe3c35b472b9b11c033b937c93b50015410ef2544b24975665ddc475b
sha256 crates/paladin-web/openapi.json  75682a178d15ac75440526746904bd56aec5c8fc5d3a86d75279047d5a7181e8
```

## D-04 comparison (`python3 -I 64-compare-spec.py openapi.before.json openapi.json`)

```
strict-equal (order-sensitive): False
equal ignoring oneOf/anyOf order: True
equal ignoring ALL key and array order (sorted-keys, arrays as-is): False
```

## Raw diff (`git diff -U2 -- crates/paladin-web/openapi.json`)

```diff
diff --git a/crates/paladin-web/openapi.json b/crates/paladin-web/openapi.json
index 01b470c..098cdbf 100644
--- a/crates/paladin-web/openapi.json
+++ b/crates/paladin-web/openapi.json
@@ -3429,10 +3429,10 @@
           "webhook": {
             "oneOf": [
-              {
-                "type": "null"
-              },
               {
                 "$ref": "#/components/schemas/WebhookRequestDto",
                 "description": "An optional webhook delivery target, validated by the write-time SSRF guard (D-42)."
+              },
+              {
+                "type": "null"
               }
             ]
@@ -3513,10 +3513,10 @@
           "cost": {
             "oneOf": [
-              {
-                "type": "null"
-              },
               {
                 "$ref": "#/components/schemas/CostDto",
                 "description": "This call's currency cost, from [`PaladinResult::cost`] (D-10, LEDGR-04). `null`\nwhen any model call in the run was unpriced or no pricing is configured --\nnever a zero stand-in (D-00c)."
+              },
+              {
+                "type": "null"
               }
             ]
@@ -3572,10 +3572,10 @@
           "webhook": {
             "oneOf": [
-              {
-                "type": "null"
-              },
               {
                 "$ref": "#/components/schemas/RunWebhookRequestDto",
                 "description": "An optional webhook delivery target for the forked run's lifecycle\nevents."
+              },
+              {
+                "type": "null"
               }
             ]
@@ -3837,10 +3837,10 @@
           "webhook": {
             "oneOf": [
-              {
-                "type": "null"
-              },
               {
                 "$ref": "#/components/schemas/WebhookRequestDto",
                 "description": "A new webhook target, if changing it -- re-validated by the write-time SSRF guard."
+              },
+              {
+                "type": "null"
               }
             ]
@@ -3946,10 +3946,10 @@
           "cost": {
             "oneOf": [
-              {
-                "type": "null"
-              },
               {
                 "$ref": "#/components/schemas/CostDto",
                 "description": "This run's cost, derived from the ledger's settlements for `run_id` at read\ntime (D-10) -- `null` when no ledger backend is configured, the run has no\nsettled spend, or its settlements span more than one currency. Never\npersisted on the run row; a ledger read failure degrades this to `null`\nrather than failing the read (D-08)."
+              },
+              {
+                "type": "null"
               }
             ]
@@ -4012,10 +4012,10 @@
           "submitted_by": {
             "oneOf": [
-              {
-                "type": "null"
-              },
               {
                 "$ref": "#/components/schemas/RunAttributionDto",
                 "description": "The principal recorded when this run was submitted (D-19): the tenant and the API\nkey's configured name, never the key value or the role. `null` for a run with no\nrecorded principal -- schedule-fired, submitted from the same process, or\nsubmitted before v0.11 (D-10). Always serialised, mirroring `cost`."
+              },
+              {
+                "type": "null"
               }
             ]
@@ -4033,10 +4033,10 @@
           "webhook": {
             "oneOf": [
-              {
-                "type": "null"
-              },
               {
                 "$ref": "#/components/schemas/RunWebhookDto",
                 "description": "The webhook delivery target, if any -- `secret` redacted to `\"***\"`\n(mirrors `schedule_controller::WebhookResponseDto`'s identical\nprecedent; the raw signing secret is never echoed back)."
+              },
+              {
+                "type": "null"
               }
             ]
@@ -4214,10 +4214,10 @@
           "webhook": {
             "oneOf": [
-              {
-                "type": "null"
-              },
               {
                 "$ref": "#/components/schemas/WebhookResponseDto",
                 "description": "The webhook delivery target, if any -- `secret` redacted to `\"***\"` (T-27-14-03)."
+              },
+              {
+                "type": "null"
               }
             ]
@@ -4258,10 +4258,10 @@
           "webhook": {
             "oneOf": [
-              {
-                "type": "null"
-              },
               {
                 "$ref": "#/components/schemas/RunWebhookRequestDto",
                 "description": "An optional webhook delivery target for this run's lifecycle events\n(D-40) -- validated by the write-time SSRF guard (D-42) before the\nrun is ever persisted."
+              },
+              {
+                "type": "null"
               }
             ]
```

## Hunk classification (D-01, D-03)

The diff has 9 hunks, 27 insertions and 27 deletions: exactly the research's 9 hunks / 54 lines (D-06 says a
different count would not be a finding by itself; here the count matches).

Rule applied (D-04): the comparison prints `equal ignoring oneOf/anyOf order: True`, so every hunk is
reorder-only by proof. The hunks were also read by hand: each moves the `{"type": "null"}` member of a nullable
`oneOf` from first to last, leaving the `$ref` member and its `description` unchanged. A hunk that changes a type,
a schema or field name, a required list, a path, a parameter or a status code would be wire-visible; none does.

| # | Old line | Schema | Property | Class | Reason |
|---|----------|--------|----------|-------|--------|
| 1 | 3429 | CreateScheduleRequest | webhook | reorder-only | oneOf member order only: `{"type":"null"}` moved after the WebhookRequestDto `$ref`; same member set |
| 2 | 3513 | ExecuteResponse | cost | reorder-only | oneOf member order only: `{"type":"null"}` moved after the CostDto `$ref`; same member set |
| 3 | 3572 | ForkThreadRequest | webhook | reorder-only | oneOf member order only: `{"type":"null"}` moved after the RunWebhookRequestDto `$ref`; same member set |
| 4 | 3837 | PatchScheduleRequest | webhook | reorder-only | oneOf member order only: `{"type":"null"}` moved after the WebhookRequestDto `$ref`; same member set |
| 5 | 3946 | RunResponse | cost | reorder-only | oneOf member order only: `{"type":"null"}` moved after the CostDto `$ref`; same member set |
| 6 | 4012 | RunResponse | submitted_by | reorder-only | oneOf member order only: `{"type":"null"}` moved after the RunAttributionDto `$ref`; same member set |
| 7 | 4033 | RunResponse | webhook | reorder-only | oneOf member order only: `{"type":"null"}` moved after the RunWebhookDto `$ref`; same member set |
| 8 | 4214 | ScheduleResponse | webhook | reorder-only | oneOf member order only: `{"type":"null"}` moved after the WebhookResponseDto `$ref`; same member set |
| 9 | 4258 | SubmitRunRequest | webhook | reorder-only | oneOf member order only: `{"type":"null"}` moved after the RunWebhookRequestDto `$ref`; same member set |

Wire-visible hunks: 0 of 9

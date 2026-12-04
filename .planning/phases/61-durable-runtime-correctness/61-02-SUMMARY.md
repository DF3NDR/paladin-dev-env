---
phase: 61-durable-runtime-correctness
plan: 02
subsystem: config
tags: [treasurer, config-loader, serde, deserialize_any, precision, FIXES-12]

requires:
  - phase: 41
    provides: "Treasurer allowance config (AllowanceEntryConfig amount/lifetime decimal strings)"
provides:
  - "money_string / money_string_opt: one shared lossless-or-refuse deserializer on all seven Treasurer money fields"
  - "An unquoted money number with more than 15 significant digits is refused at load with a quote-it message"
  - "Boundary table (15/16/17/19 digits, i64 edge, 20-digit integer, Option paths) and 19-digit price and allowance load refusals"
  - "config.example.yml operator guidance to quote long money values"
affects: [61-08 CHANGELOG entries]

tech-stack:
  added: []
  patterns:
    - "deserialize_any visitor to tell a quoted string (visit_str) from a number (visit_i64/u64/f64) behind the config crate's Value"
    - "Option money fields through a private newtype whose Deserialize applies the shared rule"

key-files:
  created: []
  modified:
    - src/config/treasurer.rs
    - tests/config_example_roundtrip.rs
    - config.example.yml

key-decisions:
  - "Rule decided from the parsed f64 alone: shortest round-trip decimal (format!(\"{:e}\")) with more than 15 significant digits (f64::DIGITS) is refused; integers and quoted strings are never altered"
  - "Accepted residual (T-61-09): a value typed with 18 or more digits that collapses to 15 or fewer (0.1000000000000000055 -> 0.1) is accepted; closing it needs the loader change D-12 rejected"
  - "Helpers stay private to the module; field types stay String / Option<String>, so make api-surface shows no diff"

patterns-established:
  - "Refusal tests call Settings::load_from_file directly and assert on the Err text (load_refusal_text), since load_probe_row panics"

requirements-completed: [FIXES-12]

duration: 1 session plus one checkpoint resume
completed: 2026-12-04
status: complete
---

# Phase 61 Plan 02: Lossless-or-Refuse Money Deserializer Summary

**An unquoted Treasurer money number whose f64 cannot hold it exactly (more than 15 significant digits) is now refused at load with a "write this as a quoted string" error naming its key, on all seven price and allowance fields, while quoted strings and every credible unquoted value (2.50, 10.00, 0.075, 15) load exactly as before.**

## Performance

- **Tasks:** 2 of 2 (Task 1 tracer, Task 2 auto/tdd)
- **Commits:** f25229e (Task 1), a51d9de (Task 2)

## Accomplishments

- Task 1 (tracer): private `MoneyVisitor` plus `money_string` on `PriceRowConfig.prompt`, proven end to end through `Settings::load_from_file` (tracer gate approved by the user).
- Task 2: `money_string_opt` (via private `MoneyString` newtype) and the rule applied to the other six fields: `completion`, `cache_read`, `cache_write`, `reasoning`, `AllowanceEntryConfig.amount`, `lifetime`. Counts outside the test module: 3 `money_string`, 4 `money_string_opt`.
- Unit tests `money_string_refuses_only_lossy_unquoted_numbers` (table: 123456789.012345 ok; 1234567890.123456, 1234567890.1234567, 1234567890.123456789 refused; 1234567890123456789 exact; 12345678901234567890 refused; 2.50/10.00/0.075/15 keep value; quoted byte-identical), `money_string_names_the_expected_kind_for_a_boolean`, `money_string_opt_keeps_none_and_applies_the_rule`, and `every_money_field_refuses_an_unquoted_nineteen_digit_number` (all seven fields, error names the field and says to quote).
- Integration tests `unquoted_nineteen_digit_price_is_refused_at_load` and `unquoted_nineteen_digit_allowance_amount_is_refused_at_load`.
- config.example.yml: a sentence in the price-format paragraph and in the allowance bullet (2 occurrences of "15 significant digits").

## RED evidence

Task 1: before the change, `unquoted_nineteen_digit_price_is_refused_at_load` failed in `load_refusal_text` with the panic "Settings::load_from_file accepted a config that must be refused": the load returned Ok because `1234567890.123456789` silently became `1234567890.1234567`.

Task 2: with `money_string_opt` defined but the six remaining fields not yet routed, `every_money_field_refuses_an_unquoted_nineteen_digit_number` failed: `completion` loaded as `1234567890.1234567` (`expect_err` panicked on an Ok(Wrapper ...)). Note: the `money_string_opt` function had to exist for the test module to compile, so the Option probe test compiled green on its own; the field-routing tests carried the red.

## Verification

- `cargo test --offline -p paladin-ai --lib config::treasurer`: 54 passed
- `cargo test --offline -p paladin-ai --test config_example_roundtrip`: 16 passed (including `quoted_money_strings_arrive_byte_identical`, `unquoted_credible_prices_keep_their_decimal_value`, `full_fixture_carries_every_example_key`, `verbatim_example_round_trips_through_load_from_file`)
- `cargo clippy --offline -p paladin-ai --all-targets -- -D warnings`, `cargo fmt --all --check`: clean
- `make api-surface`: unchanged (4331 items)
- Security: no new endpoints or trust boundaries; the refusal message never echoes the value (T-61-08). `make security` was not run for this config-only change.

## Deviations from Plan

None - plan executed as written. One ordering note: the plan said the Option cases fail before step 2; they cannot compile without `money_string_opt`, so the function was added first and the routing tests provided the red (see RED evidence).

## Known Stubs

None.

## Threat Flags

None.

## Self-Check: PASSED

- src/config/treasurer.rs, tests/config_example_roundtrip.rs, config.example.yml modified and committed
- Commits f25229e and a51d9de present in git log

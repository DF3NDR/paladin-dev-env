---
status: testing
phase: 61-durable-runtime-correctness
source: [61-VERIFICATION.md]
started: 2026-12-07T00:00:00Z
updated: 2026-12-07T00:00:00Z
---

## Current Test

number: 3
name: "CI: Semver Checks, Postgres Storage Contract Suites (live server) on the final commit, coverage floor 82%"
expected: |
  Semver Checks reports only the two registered breaks and whether the paladin-ai facade is
  also flagged; the Postgres suite passes including the transition_with_outcome clauses;
  coverage at or above 82%.
awaiting: user response

## Tests

### 1. Owner confirms that the D-18 reading satisfies ROADMAP criterion 1 and FIXES-07 (at most one execution and one Treasurer settlement)
expected: Either accept D-18 as the delivered guarantee (then add the override entry suggested in 61-VERIFICATION.md under Observable Truths, row 1b) or reopen FIXES-07 for the agent-kind routes. Background: on agent-kind routes a terminal write that changes nothing leaves the row Running, and redelivery re-executes under the next attempt (two LLM calls and two settlements for that run); the fault matrix asserts that count exactly. Graph routes with a durable Waypoint have 0 extra executions.
result: pass

### 2. CI: Build & Test (cli) in feature-flags.yml, and the 20-run bar for treasury_spend_prints_one_row_per_currency there
expected: Job green; the treasury test passes in the job where F-58-03 originally failed. Background: the flake's cause was not established (D-19); the counted 20 local runs used `cli,llm-openai,llm-anthropic,llm-deepseek` because the plan's literal `cli,llm-deepseek` set fails seven unrelated `config::agent_runtime` tests deterministically.
result: pass

### 3. CI: Semver Checks, Postgres Storage Contract Suites (live server) on the final commit, coverage floor 82%
expected: Semver Checks reports only the two registered breaks (`RunRepositoryPort::transition_with_outcome`, `RunStatusValue::Cancelled`) and whether the paladin-ai facade is also flagged; the Postgres suite passes including the `transition_with_outcome` clauses; coverage at or above 82%. Background: none of these ran locally on the final commit; the only live Postgres proof is at plan 61-01's commit.
result: [pending]

## Summary

total: 3
passed: 2
issues: 0
pending: 1
skipped: 0
blocked: 0

## Gaps

# Phase 69: Credential & Config Hygiene - Discussion Log

> **Audit trail only.** Do not use as input to planning, research, or execution agents.
> Decisions are captured in CONTEXT.md — this log preserves the alternatives considered.

**Date:** 2026-12-15
**Phase:** 69-credential-config-hygiene
**Areas discussed:** Treasurer secret rules, Worker pod config, Env-race strategy, Feature-stub dispositions

---

## Treasurer secret rules

### Empty `APP_TREASURER_ALLOWANCE_WEBHOOK_SECRET` with a YAML secret present

| Option | Description | Selected |
|--------|-------------|----------|
| Ignore it, keep YAML | Empty counts as not set; the YAML secret stays | ✓ |
| Refuse at boot | Typed startup error naming the variable | |
| Ignore and warn | Keep YAML and log one warning | |

### Which values are refused as a placeholder

| Option | Description | Selected |
|--------|-------------|----------|
| Any value containing `${` | Same rule as Phase 54 D-01 for `http.auth.api_keys` | ✓ |
| Only an exact `${NAME}` | Embedded placeholders would slip through | |

### Which sources the refusal applies to

| Option | Description | Selected |
|--------|-------------|----------|
| Final value, YAML or env | Checked after the env overlay; a YAML placeholder overridden by a real env secret boots | ✓ |
| YAML value too, even if env overrides | Strictest; breaks placeholder-as-documentation | |

### Scope of the shipped-example pin test

| Option | Description | Selected |
|--------|-------------|----------|
| Every shipped example boots clean | `config.example.yml` and the k8s example config load with no placeholder refusal | ✓ |
| Treasurer examples only | Only files showing a webhook block | |
| You decide | Planner picks after research | |

**User's choice:** the recommended option each time.
**Notes:** none.

---

## Worker pod config

### How workers get a config without admin keys

| Option | Description | Selected |
|--------|-------------|----------|
| Separate Secret object | New worker Secret; worker mounts only that | ✓ |
| Second key in the same Secret | `worker-config.yml` key in `paladin-server-secrets` | |
| Document the exposure only | README note; criterion not met | |

### Worker and `http.auth`

| Option | Description | Selected |
|--------|-------------|----------|
| Worker ignores http.auth | Worker stops validating/requiring the block; config omits it | ✓ |
| Ship auth disabled in the worker file | No code change; `enabled: false` in the example | |
| You decide | Planner picks after research | |

### Proof

| Option | Description | Selected |
|--------|-------------|----------|
| Offline check in check-gates | Script fails on the server-Secret mount or `api_keys` in worker config | ✓ |
| Recorded evidence only | One-time capture in the evidence file | |

### Provider key source for the worker

| Option | Description | Selected |
|--------|-------------|----------|
| Worker Secret holds its own copy | Worker references `paladin-server-secrets` nowhere | ✓ |
| Keep the secretKeyRef to the server Secret | Only the config mount moves | |

**User's choice:** the recommended option each time.
**Notes:** none.

---

## Env-race strategy

### Mechanism

| Option | Description | Selected |
|--------|-------------|----------|
| Inject the env source | Overlays take a lookup; tests pass a map, no `set_var` | ✓ |
| serial_test on writers and readers | Lock covers readers too | |
| Own test binary for mutators | Mutating tests move to dedicated binaries | |

### Scope

| Option | Description | Selected |
|--------|-------------|----------|
| All of it, guard at zero | Convert all 324 calls; check-gates fails on new ones | ✓ |
| src/config only, rest serialised | Two mechanisms | |
| You decide | Planner sets the boundary | |

### Public API shape

| Option | Description | Selected |
|--------|-------------|----------|
| Additive, old methods kept | Old methods delegate to the lookup-taking form | ✓ |
| Crate-private seam only | No public change; external tests cannot use it | |
| Replace the old methods | Breaking change | |

### Config round-trip test

| Option | Description | Selected |
|--------|-------------|----------|
| Make the claim true | Load through the injected lookup with an empty env | ✓ |
| Correct the doc claim | Keep `Settings::new()`, fix the doc | |

**User's choice:** the recommended option each time.
**Notes:** none.

---

## Feature-stub dispositions

| Stub | Options presented | Selected |
|------|-------------------|----------|
| `trigger.rs:216` JSONPath payload matching | Typed refusal / Implement / Remove | Typed refusal |
| `trigger.rs:261` cooldown | Typed refusal / Implement / Remove | Typed refusal |
| `service_runner.rs:601` notification adapters | Typed refusal / Implement / Remove the TODO, keep behaviour | Typed refusal |
| `council_service.rs:734` stale test comment | Delete the comment / Leave it / More Env-race questions first | Delete the comment |

**User's choice:** the recommended option each time.
**Notes:** none.

---

## Claude's Discretion

- HYG-01 (header name `X-Api-Key`, no redirects, URL stripped from errors), HYG-05 (allowlist
  filter before the bound), HYG-06 (success line only at zero failures), HYG-08 (pin to 1.1.7).
  Presented as defaults before area selection; the user did not ask to discuss them.
- Names of new error variants, the worker Secret, the lookup type and the new check scripts.

## Deferred Ideas

- JSONPath payload-condition matching for triggers.
- Trigger cooldown with last-execution tracking.
- Notification channel adapter bridges.

## Todo handling

The matcher returned all 33 pending todos. The ten tagged `resolves_phase: 69` were folded without a
per-todo question; the other 23 carry tags for other phases and were left there.

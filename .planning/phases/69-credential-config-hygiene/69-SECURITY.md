---
phase: 69
slug: credential-config-hygiene
status: verified
# threats_open = count of OPEN threats at or above workflow.security_block_on severity (the blocking gate)
threats_open: 0
asvs_level: 1
block_on: high
register_authored_at_plan_time: true
created: 2026-12-24
---

# Phase 69 — Security

> Per-phase security contract: threat register, accepted risks, and audit trail.

Depth of this audit: ASVS level 1, at commit `5f93f67b`. Each mitigation was confirmed present by
locating it in the code, docs or CI configuration (file and line below). The auditor ran
`check-env-mutation.sh` (845 files, 0 mutations, 2 allowlisted), `check-worker-secrets.sh` (0
findings), `check-key-shapes.sh` (0 findings) and the env-mutation and worker-secrets harnesses
(35 and 19 assertions); all passed. Cargo was not run: the Rust tests cited below were located,
not executed. Behavioural proof is the phase's own tests, `69-VERIFICATION.md`, CI, and the owner's
runs in `69-UAT.md` (News API header, worker pod on a kind cluster). No static taint analysis gates
this code (see `.github/instructions/security.instructions.md`, "Known gap: no Rust SAST").

---

## Trust Boundaries

| Boundary | Description | Data Crossing |
|----------|-------------|---------------|
| process environment -> configuration | `APP_*` and provider variables overlay YAML settings through an injected lookup | Credentials, connection strings, flags |
| adapter -> News API | Outbound HTTPS request carrying the provider key in a header | API key |
| object store / provider response -> error text and logs | Remote-supplied strings are embedded in errors | Untrusted text, possible secrets |
| operator-written config -> server boot | Shipped and operator configs are validated before services start | Webhook secrets, API keys, placeholders |
| API Secret -> worker pod | Worker pods must not mount the API Deployment's Secret | Admin API keys |
| caller -> worker `/v1` routes | A worker serves health and readiness only | Bearer credentials |
| repository -> CI gates | Shell gates and allowlists decide whether a change is admitted | Source files, allowlist entries |

---

## Threat Register

| Threat ID | Category | Component | Severity | Disposition | Mitigation | Status |
|-----------|----------|-----------|----------|-------------|------------|--------|
| T-69-01 | Tampering | `Settings::new` / getters | medium | mitigate | `src/config/settings.rs:184-186`, `241-243`, `274-276` onward (getters pass `process_env`); test `:1107` | closed |
| T-69-02 | Information Disclosure | doc tests, test maps | low | mitigate | env gate: 0 writes beyond `RUST_BACKTRACE`, `NO_COLOR`; no doc comment calls `set_var`/`remove_var`; inert literals (`settings.rs:948`) | closed |
| T-69-03 | Tampering | gate scope | medium | mitigate | `scripts/check-env-mutation.sh:256-263` PROBE_TARGET_MISSING; harness exit-2 cases pass | closed |
| T-69-04 | Repudiation | allowlist | low | mitigate | `scripts/check-env-mutation.sh:196`, `:202`, `:273` (malformed, unreasoned, stale fail) | closed |
| T-69-05 | Information Disclosure | gate output | low | mitigate | `scripts/check-env-mutation.sh:252` (path and line only); harness "value never printed" passes | closed |
| T-69-06 | Information Disclosure | News API URL | high | mitigate | `crates/paladin-content/src/adapters/input/news_api_fetcher.rs:113-129` (sensitive `X-Api-Key`), `:135` URL has no key; tests `:372`, `:624`; owner run `69-UAT.md` test 1 | closed |
| T-69-07 | Information Disclosure | redirect handling | high | mitigate | `news_api_fetcher.rs:94` `Policy::none()`; 302 test `:657` expects 0 hits on second host | closed |
| T-69-08 | Information Disclosure | error text, `Debug` | medium | mitigate | `news_api_fetcher.rs:32` redacting `Debug`, `:79` status shape check, `:216`, `:232` `without_url()`; tests `:603`, `:686`, `:703`. Residual IN-07 accepted (AR-69-04) | closed |
| T-69-09 | Tampering (log injection) | `s3_error_code` | medium | mitigate | `crates/paladin-storage/src/minio.rs:180-198` whole-token check, `unknown` on miss; tests `:1447-1465` | closed |
| T-69-10 | Elevation of Privilege | `Trigger::matches_event` | high | mitigate | `crates/paladin-core/src/platform/container/trigger.rs:289-293` fails closed, also `start_processing` `:386`; literal and serde tests `:860-900` | closed |
| T-69-11 | Tampering | listener registration | medium | mitigate | `src/application/services/orchestration/mod.rs:895-901` (names index), `:1012-1014`; tests `:1899`, `:1962` | closed |
| T-69-12 | Information Disclosure | error text | low | mitigate | `trigger.rs:61-74` names the feature only; test `mod.rs:1899` asserts no JSONPath | closed |
| T-69-13 | Repudiation | onboarding summary | low | mitigate | `src/application/cli/commands/onboarding.rs:314-325`, used at `:387`; tests `:664-697` | closed |
| T-69-14 | Tampering (supply chain) | `cargo-release` install | low | mitigate | `.devcontainer/Dockerfile.dev:131` `--locked --version 1.1.7`, matches `release.toml:49` | closed |
| T-69-15 | Elevation of Privilege | worker `/v1` routes | high | mitigate | `src/bin/paladin-server.rs:466-481` (`enabled: true`, no keys, no verifier); 401 test with forged key `:1294`; owner cluster run `69-UAT.md` test 2 | closed |
| T-69-16 | Spoofing | role variable | medium | mitigate | `src/infrastructure/web/run_api_wiring.rs:1270-1277` exact match; `paladin-server.rs:173`. See residual 1 | closed |
| T-69-17 | Elevation of Privilege (spend) | allowance on worker | high | mitigate | `run_api_wiring.rs:1375-1385`, `:1779-1791`; over-allowance worker test `:5127` | closed |
| T-69-18 | Information Disclosure | boot error text | low | mitigate | `run_api_wiring.rs:1274-1276` never echoes the value; test `:5002` | closed |
| T-69-19 | Tampering | guardrail/budget overlays | medium | mitigate | `src/config/env_utils.rs:84-86` production passes `process_env`; overlays in `agent_runtime.rs`, `trace.rs`, `engine.rs`, `node_cache.rs` take the lookup | closed |
| T-69-20 | Denial of Service (test flake) | env readers | low | mitigate | env gate: no writes in those four files | closed |
| T-69-21 | Tampering | webhook SSRF overlay | medium | mitigate | `src/config/webhooks.rs:133-145` bool/u32/u64 parse; `:192-208` non-bool keeps guard on | closed |
| T-69-22 | Denial of Service (test flake) | env readers | low | mitigate | env gate: no writes in plan 08's ten files | closed |
| T-69-23 | Repudiation | notification service | medium | mitigate | `src/config/setup/service_runner.rs:598-600` typed refusal, `:622-625` warn, `:170` propagates with `?` | closed |
| T-69-24 | Information Disclosure | credential overlays | medium | mitigate | `crates/paladin-notifications/src/email_notification_adapter.rs:84-98` redacts password; message `service_runner.rs:653-657`; test `:1128` | closed |
| T-69-25 | Denial of Service | default boot | low | mitigate | test `service_runner.rs:1103` | closed |
| T-69-26 | Spoofing | webhook signature | high | mitigate | `src/config/treasurer.rs:597-608` refuses `${`; reached at boot via `paladin-server.rs:157-160`; tests `:1901`, `:1926` | closed |
| T-69-27 | Tampering | empty env override | high | mitigate | `treasurer.rs:1068-1073` filters empty before assignment; test `:1971` | closed |
| T-69-28 | Information Disclosure | refusal text | low | mitigate | `treasurer.rs:603-607`; test `:1901` asserts no value | closed |
| T-69-29 | Information Disclosure | store builder errors | medium | mitigate | `run_api_wiring.rs:344-346`, `436-438`, `599-601`; tests `:5271`, `:5288` | closed |
| T-69-30 | Tampering | public builders | low | mitigate | `run_api_wiring.rs:406-411` passes `process_env`; test `:5333` | closed |
| T-69-31 | Tampering | `RUST_LOG` write | medium | mitigate | `src/infrastructure/adapters/logs/system_log_adapter.rs:188-192` `parse_filters`, precedence kept; no production write | closed |
| T-69-32 | Information Disclosure | provider listing tests | low | mitigate | `tests/unit/llm/provider_factory_test.rs` uses lookups; env gate: no key written | closed |
| T-69-33 | Elevation of Privilege (spend) | eval live flag | low | mitigate | `crates/paladin-eval/src/runner.rs:1106-1123` injected lookup; test `:1730` | closed |
| T-69-34 | Tampering | boot validation | medium | mitigate | `paladin-server.rs:103-104`, `143-165`; tests `:936`, `:966`, `:1102` | closed |
| T-69-35 | Information Disclosure | cadence/provisioner errors | medium | mitigate | `hunter2` assertions in `src/infrastructure/cadence.rs:335-360`, `src/infrastructure/web/facade_provisioner.rs:870-905` | closed |
| T-69-36 | Information Disclosure | mock keys in tests | low | mitigate | env gate: none set on the test process; child `env_remove` `tests/integration/cli_integration_test.rs:68` | closed |
| T-69-37 | Tampering | CLI export store selection | low | mitigate | `src/application/cli/commands/run.rs:177-183`, `graph.rs:86-91` pass `process_env` | closed |
| T-69-38 | Elevation of Privilege | worker Secret mount | high | mitigate | `k8s/server/worker-deployment.yaml:133`, `:165` use `paladin-worker-secrets`; example has no `http` block; `check-worker-secrets.sh` passes; owner cluster run `69-UAT.md` test 2. See residual 4 | closed |
| T-69-39 | Tampering | gate bypass | medium | mitigate | `scripts/check-worker-secrets.sh:99`, `:107`, `:122`; harness comment and look-alike cases pass | closed |
| T-69-40 | Spoofing | shipped placeholders | medium | mitigate | `tests/shipped_config_boot_test.rs:225`, planted red case `:356` | closed |
| T-69-41 | Information Disclosure | example files | low | mitigate | `k8s/server/worker-secret.yaml.example:38`, `:43`, `:53` (`REPLACE_ME`, empty, `${...}` reference); key-shape gate passes | closed |
| T-69-42 | Tampering | gate wiring | medium | mitigate | `.github/workflows/ci.yml:214`, `:222` (no `if:` or `continue-on-error`); `Makefile:301` | closed |
| T-69-43 | Repudiation | allowlist growth | low | mitigate | `check-env-mutation.sh:202`, `:246`, `:273` (reason, path and snippet, stale). See residual 5 | closed |
| T-69-44 | Elevation of Privilege | worker manifests | high | mitigate | `ci.yml:222` runs `check-worker-secrets.sh`. See residual 4 | closed |
| T-69-45 | Elevation of Privilege | operator upgrade of workers | high | mitigate | `MIGRATION.md:52` (M-B-90: Secret, image, then role and re-apply), item 38 `:208`. See residual 2 | closed |
| T-69-46 | Repudiation | API surface | low | mitigate | one refresh commit `1463b951`; per-plan trace in `69-17-SUMMARY.md` | closed |
| T-69-47 | Tampering (supply chain) | dependencies | low | mitigate | `Makefile:495` `security: audit deny`; pass recorded `69-17-SUMMARY.md:127`; CI runs both; no Snyk step | closed |
| T-69-48 | Repudiation | `shipped_configs_in` skip | medium | mitigate | `shipped_config_boot_test.rs` skip needs image shape, listed path and absence; controls `:437-500` | closed |
| T-69-49 | Repudiation | CI status of G-69-3 | medium | mitigate | `69-18-SUMMARY.md:87`, `:173-183` state the Docker job was unconfirmed | closed |
| T-69-50 | Repudiation | `notifications_opted_in` | medium | mitigate | `service_runner.rs:669-675`; tests `:1079`, `:1091`, `:1166` | closed |
| T-69-51 | Denial of Service | embedders unwrapping the field | low | mitigate | `MIGRATION.md:56` (M-B-94), `:212` (item 42), `CHANGELOG.md:80` | closed |
| T-69-52 | Repudiation | start-up order of refusal | low | accept | `69-19-PLAN.md` threat model; stated in `MIGRATION.md:56`; review WR-02 kept open (AR-69-02) | closed |
| T-69-53 | Information Disclosure | `Settings::new` env read | high | mitigate | `settings.rs:146-165`, `:185`; unit test `:947` (`Display` and `Debug`); real binary `tests/cli/arsenal_list_env_test.rs` | closed |
| T-69-54 | Denial of Service | `Settings::new` | medium | mitigate | `settings.rs:151-156`; `arsenal_list_env_test.rs:64`, `:84` require exit 0 | closed |
| T-69-55 | Tampering | silent loss of override | medium | mitigate | `settings.rs:157-161` refuses; `arsenal_list_env_test.rs:74` requires exit 1 and the name | closed |
| T-69-56 | Tampering | control chars in names | low | mitigate | `settings.rs:159` `{name:?}`; test `:965-977` | closed |
| T-69-57 | Information Disclosure | `config` crate quotes value | low | accept | `69-20-PLAN.md` threat model; `deferred-items.md` "From 69-20" (AR-69-03). See residual 3 | closed |
| T-69-SC | Tampering | package installs (20 plans) | low | accept | each plan's threat model; no `Cargo.toml` or `Cargo.lock` change since `45fd5dda^`; only the devcontainer `cargo-release` pin moved 1.1.2 to 1.1.7 (AR-69-01) | closed |

*Status: open · closed · open — below high threshold (non-blocking)*
*Severity: critical > high > medium > low — only open threats at or above workflow.security_block_on count toward threats_open*
*Disposition: mitigate (implementation required) · accept (documented risk) · transfer (third-party)*

Threat flags in the summaries: 16 summaries carry a `## Threat Flags` section and each says "None"
or "None new"; 69-16, 69-18, 69-19 and 69-20 have no section. No unregistered flag.

### Residual notes (non-blocking, not counted in threats_open)

1. **T-69-16:** a non-Unicode `PALADIN_SERVER_ROLE` is read as unset and selects `api` instead of
   refusing boot (`paladin-server.rs:173`, review IN-10). This goes against the plan's "any other
   value refuses boot", but it falls to the fail-closed role.
2. **T-69-45:** the upgrade ordering is documented, but the shipped worker manifest does not boot
   as written: `69-UAT.md` test 2 needed extra build features and two waypoint-store variables. It
   fails closed and predates the phase. The "no worker left crash-looping" aim is not fully met.
   Follow-up: `.planning/todos/pending/2026-12-24-server-image-and-worker-manifest-cannot-boot-as-shipped.md`.
3. **T-69-57:** a credential in a wrongly named variable, such as `APP_QUEUE=redis://u:pw@h`, is
   quoted in the error (review WR-08, reproduced in `69-VERIFICATION.md`).
4. **T-69-38 / T-69-44:** the worker gate only rejects the name `paladin-server-secrets`; a renamed
   copy of the API Secret would pass (IN-03).
5. **T-69-43:** one allowlist entry exempts every line in its file that contains the snippet, and
   the gate skips doc comments (IN-02).
6. **Outside the declared scope:** `Makefile` `setup` still installs `cargo-release` unpinned (plan
   69-05 left it), and `s3_error_code` rejects only AWS-key-id-shaped tokens (IN-01).

---

## Accepted Risks Log

| Risk ID | Threat Ref | Rationale | Accepted By | Date |
|---------|------------|-----------|-------------|------|
| AR-69-01 | T-69-SC | No package added; one dev-tool version bump (`cargo-release`) | Plan-time disposition (plans 69-01..20) | 2026-12-15, 2026-12-22 |
| AR-69-02 | T-69-52 | The notifications refusal still comes after live services start | Plan-time disposition (plan 69-19) | 2026-12-22 |
| AR-69-03 | T-69-57 | Behaviour unchanged since 0.11.1; no correctly named credential variable can trigger it. A credential placed under a wrong `APP_*` name is quoted in the error (WR-08) | Plan-time disposition (plan 69-20), not an owner override | 2026-12-22 |
| AR-69-04 | T-69-08 residual (IN-07) | A server echoing a key-sized `status` would be quoted; it must already hold the key | Owner override (UAT test 5, `69-VERIFICATION.md`) | 2026-12-23 |

*Accepted risks do not resurface in future audit runs.*

---

## Security Audit Trail

| Audit Date | Threats Total | Closed | Open | Run By |
|------------|---------------|--------|------|--------|
| 2026-12-24 | 58 | 58 | 0 | gsd-security-auditor (via /gsd-verify-work 69) |

---

## Sign-Off

- [x] All threats have a disposition (mitigate / accept / transfer)
- [x] Accepted risks documented in Accepted Risks Log
- [x] `threats_open: 0` confirmed
- [x] `status: verified` set in frontmatter

**Approval:** verified 2026-12-24

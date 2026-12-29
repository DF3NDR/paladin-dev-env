# Changelog

All notable changes to `paladin-core` will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project follows lockstep workspace versioning.

## [Unreleased]

### Added

- `platform::container::trigger::TriggerConditionError` (`#[non_exhaustive]`; `PayloadConditionsUnsupported`, `CooldownUnsupported`) and `TriggerCondition::validate`, which refuses a condition that sets a payload condition or a cooldown, neither of which is implemented. The messages never echo a JSONPath or a payload value (HYG-09, D-13, D-14)

### Changed

- `Trigger::matches_event` now returns `false`, and `Trigger::start_processing` now returns `Err`, for a trigger whose condition carries a payload condition or a `cooldown_seconds` (it used to match every event and ignore the cooldown). `Trigger::new` and `Trigger::with_config` are unchanged and stay infallible. Behaviour change, no signature change (HYG-09, D-21, D-17)

- `VisionError::PostSendFailure(String)` and `#[non_exhaustive]` on `VisionError`: a vision call that failed after its request was sent, and may have been billed, is a typed do-not-re-send error instead of a retryable `ProviderError` (WR-06, D-23). A downstream `match` on `VisionError` needs a wildcard arm. Breaking; see MIGRATION 12.2 (RESP-05, RESP-07)


- `FieldVersionService::create_field_version` takes `(field_id, entity_id, &value, change_type,
  created_by, change_summary)` instead of a `Field<T>`, and `restore_field_version` no longer builds
  a field value (ADR-0067 (c), D-01). `node_id` is `entity_id` on `FieldVersion`,
  `FieldVersionHistory` and `FieldVersionComparison`, and `get_node_field_versions` is
  `get_entity_field_versions` on `FieldVersionRepository` and `FieldVersionService` (ADR-0067, D-06).
  `FieldVersion` JSON written with `node_id` still loads, a document carrying both keys is rejected,
  new writes emit only `entity_id`, and a v0.11.x reader cannot read the new key (ADR-0067, D-07).
  `CollectionType` / `Item`, `FieldVersionService` and `CollectionVersionService` are documented as
  kept under Option C, in-memory only, replacing the "retained pending review" wording (ADR-0067,
  D-02). Breaking; see MIGRATION 12.2 (ENTITY-07)

- `TimeoutPolicy` and `PaladinError::transience` rustdoc state the Phase 66 D-21 exception: a bound that cuts an attempt with a non-resendable model request in flight is classified `Permanent` (the Paladin wall clock reports it as `PaladinError::LlmFailure`), where every other timed-out attempt stays `Transient`. Documentation only; no API change. See MIGRATION 12.1 M-B-73.

- `PaladinData::default()` names `gpt-4o-mini` (it was `gpt-4`), so a Paladin or `PaladinBuilder` that never sets the model sends `gpt-4o-mini`; rustdoc examples and tests name seeded ids instead of the retired `gpt-4` (MODEL-01, MODEL-03; MIGRATION 12.1 M-B-79). This crate is published as `paladin-ai-core`.

### Removed

- `Field<T>` (`base::entity::field`) and the comment-only `base::component::element` module
  (ADR-0067). There is no replacement type: a consumer models the value in its own `Entity<T>`
  payload. `Battlefield`'s `FieldName` / `FieldSpec` are where named, typed fields live now, on graph
  state; they are a successor concept and not a drop-in replacement for `Field<T>` (D-04). Breaking;
  see MIGRATION 12.2 (ENTITY-07)

## [0.11.1] - 2026-11-06

### Added

- `RunReadScope::permits_thread` -- the thread-visibility rule: a thread belongs to the tenant of
  its owner run (the earliest run carrying `submitted_by`, ordered `submitted_at` then `run_id`
  ascending; when no run is attributed, the earliest run overall, which only `All` sees); `All`
  sees every thread, a `Tenant` scope sees a thread only when its owner run is attributed to that
  tenant, and a thread with no run is visible to `All` only (TENANT-03, Phase 53; Phase 57 D-02
  replaced the latest-run wording, which never shipped in a release). The parameter is named
  `owner`; the predicate is unchanged.
- `RESERVED_PRINCIPAL_LITERALS` (`open-access`, `unattributed`) and `RESERVED_KEY_NAME_LITERALS`
  (`anonymous`) in `platform::container::principal` -- the one source for the literals a
  configured API key name or tenant may not take, exact and case-sensitive. `TenantId::new` is
  unchanged and still accepts them; the root crate's `AuthConfig::validate` rejects them at config
  load (TENANT-09, Phase 53).

- `HaltReason::ModelUnpriced { model }`, wire tag `model_unpriced` (serde form `{"reason":"model_unpriced","model":"<name>"}`). It is an additive variant on a `#[non_exhaustive]` enum, recorded when an agent-kind run's model has no `treasurer.pricing` row at dispatch (`MIGRATION.md` section 11.1 `M-B-31`; FIXES-03, Phase 55 plan 55-02).

### Changed

- `FieldVersionService::get_field_version_history` (and the in-memory repository behind it) returns `Err(VersioningError::EntityNotFound(field_id))` for a field with no stored version, where it returned `Ok` with a randomly generated `node_id`; `purge_old_field_versions` on such a field still returns `Ok(0)`. `CollectionVersionService` reports a collection's count changes as `ItemAdded` / `ItemRemoved` carrying `Uuid::nil()` (the documented "item not tracked" sentinel), where it carried a random id. The rustdoc of `Field`, `CollectionType`, `Item`, the `element` module and both versioning services now says each is unfinished scaffolding retained pending the recorded base-layer review (`MIGRATION.md` section 11.1 `M-B-34`; FIXES-02, Phase 55 plan 55-05).

## [0.11.0] - 2026-10-26

### Fixed

- `HaltReason::herald_line` and `AllowanceWarning::herald_line` no longer render a window ceiling
  that has no recorded window end as a `lifetime cap`; it now reads `window` (Phase 42 review
  IN-4). Lifetime and dated window lines are unchanged.

### Added

- Phase 51 (REASON-05; plan 51-14): the crate's `cargo-semver-checks` lint table gains
  `enum_struct_variant_field_added`, the lint measured against the published 0.10.1 for
  `TraceEvent::NodeFinished`'s `reasoning_requested` and `reasoning_effective` (the
  `PaladinData` fields fire the already-allowed `constructible_struct_adds_field`). No public item
  changed.
- Phase 51 (REASON-05; plan 51-09): `TraceEvent::NodeFinished.reasoning_requested` and
  `.reasoning_effective` (`Option<String>`, `#[serde(default, skip_serializing_if =
  "Option::is_none")]`), the attempt's own requested and effective reasoning effort. A `None` pair
  serialises byte-identically to before and a row without the keys reads back with both `None`.

- Phase 51 (REASON-01; plan 51-01): `platform::container::reasoning` -- `ReasoningEffort`
  (`Off`, `Auto`, `Minimal`, `Low`, `Medium`, `High`, `XHigh`, `Max`, `Budget(u32)`; `level_rank`,
  `is_level`, `LEVELS`, `Display`, serde spellings `off auto minimal low medium high xhigh max`
  and `{"budget":n}`), `ReasoningFallback` (`Refuse` default, `NearestLower`, `NearestHigher`) and
  the response-metadata keys `REASONING_REQUESTED_METADATA_KEY` /
  `REASONING_EFFECTIVE_METADATA_KEY`. Additive: both enums are `#[non_exhaustive]`.

- Phase 50 (G-50-5a remainder (b), PARITY-05; plan 50-29): `IncurredSpend` in
  `platform::container::cost` -- the spend an operation has incurred so far, every billed call
  counted, whatever its eventual outcome: `new`, `record(usage, cost)` (usage summed saturating,
  cost under the `CostTally` rule so one unpriced call makes `cost()` `None`), `usage()`, `cost()`,
  `calls()` and `is_empty()`. `Default` is the empty spend, the neutral `(TokenUsage::default(),
  None)` pair `CostTally::record_node` ignores. It is the accumulator behind `paladin-ports`'s
  attempt spend scope.

- Phase 42 (mid-run halt and terminal status, ALLOW-03, ALLOW-05, PLAT-09; ADR-0057):
  `HaltReason` (`AllowanceExhausted`, `LedgerUnavailable`; `as_str`, `wire_json`, `herald_line`) and
  `AllowanceRefusal::details_json`; `RunFinishStatus::Cancelled` (the enum is now
  `#[non_exhaustive]`) and `TraceEvent::RunFinished.halt_reason`; `StopReason::AllowanceHalted`;
  `DerivedTokenBudget`, `RunScope.derived_token_budget` and `with_derived_token_budget`, and
  `Admission::with_derived_budget` / `derived_budget`; `Run.halt_reason`; `NoticeKind` (a `kind`
  field on `NoticeRecord` and `AllowanceNotice`) and `RunEventKind::AllowanceHalted`; the herald
  helpers `HALT_REASON_METADATA_KEY`, `ExecutionMetadata::with_halt_reason` and
  `halt_reason_display` (see `MIGRATION.md` §10.2).

- Phase 41 (allowance admission, ALLOW-01/02/04): `platform::container::allowance` module with
  `AllowanceScopeKind`, `AllowanceLimitKind`, `AllowanceRefusal`, `AllowanceWarning`,
  `AllowanceNotice`, `Admission`, `NoticeRecord`, `NoticeOutcome`, `LIFETIME_WINDOW_START` and the
  integer-only `crosses_warn_threshold`; `BalanceQuery` in `treasury_ledger`.
- `TraceEvent::AllowanceWarning` (the thirteenth variant) and `RunEventKind::AllowanceWarning`
  (`RunEventKind` is now `#[non_exhaustive]` and gains `as_str`, the one to-string source).
- `RunSchedule.created_by: Option<RunAttribution>` and `with_created_by`; `RunScope.allowance_warnings`
  and `with_allowance_warnings`; `ExecutionMetadata::with_allowance_warnings` and
  `allowance_warning_display` (see `MIGRATION.md` §10.2).

- `platform::container::cost` module: `Cost`, `CurrencyCode`, `CostError`, `PriceRow`,
  `PriceTable`, `cost_of_call`, `CostTally` — pure `i64` nano-unit fixed-point cost arithmetic, no
  floating point anywhere in the module (PRICE-02).
- `PaladinResult.cost: Option<Cost>` and `TraceEvent::NodeFinished`/`RunFinished.cost:
  Option<Cost>` additive fields, riding beside `usage` everywhere it travels (PRICE-03; see the
  root `CHANGELOG.md` and `MIGRATION.md` §10.2).
- `TraceDispatcher::total_cost()`, the synchronous twin of `total_usage()`.
- `ExecutionMetadataBuilder::cost`, `ExecutionMetadata::cost_currency`/`cost_display`, and
  `ExecutionMetadata::from_run_finished(record, model_used)` — the engine-path producer built
  from a completed run's `TraceEvent::RunFinished`.
- `platform::container::treasury_ledger` module: `LedgerScope` (with the `unattributed()`
  sentinel), `ReservationId`, `SettlementKey`, `LedgerEntryKind`, `ReserveRequest`/`SettleRequest`/
  `SettleOutcome`, `SpendGroupBy`/`SpendQuery`/`SpendRow`, `SettlementContext`, and `format_cost`
  — the ledger's domain value types (LEDGR-01), re-exported from the facade as
  `core::platform::container::treasury_ledger`.
- `RunScope.run_id: Option<RunId>` and `RunScope::with_run_id` — additive; `RunScope` stays
  `#[non_exhaustive]` (LEDGR-04).

- `platform::container::principal` module: `TenantId` (with `TENANT_ID_MAX_LEN` and
  `TenantIdError`), `PrincipalRef`, `RunAttribution` and `RunReadScope` — the tenant identifier, the
  principal reference every run submission carries, the persisted attribution and the one shared
  tenant read-scope rule (TENANT-01, PLAT-07); re-exported from the facade as
  `core::platform::container::principal`.
- `Run.submitted_by: Option<RunAttribution>` and `Run::with_submitted_by` — additive under
  `#[non_exhaustive]`, `#[serde(default, skip_serializing_if)]`, `RUN_SCHEMA_VERSION` unchanged
  (TENANT-02).
- `RunScope.ledger_scope: Option<LedgerScope>` and `RunScope::with_ledger_scope` — the ledger
  scope an agent-kind run or an HTTP agent-execute call settles under (TENANT-02).
- `LedgerScope::from_attribution(Option<&RunAttribution>)` — the one mapping from a recorded
  principal to a ledger scope; `None` yields the `unattributed` sentinel (TENANT-02).

### Changed

- `BattalionConfig` and `ConclaveConfig` now refuse, at deserialization, a document that carries a key
  Phase 44 removed (`timeout_seconds`, `retry_policy`, `error_strategy`; `timeout_seconds` on the
  Conclave), with one error naming each key, its `aegis.*` replacement and MIGRATION.md `M-B-06`, instead of
  ignoring it (D-23, Phase 46 plan 46-08); unrelated unknown keys still load and the struct shapes and
  `Serialize` output are unchanged.

- **BREAKING:** `TraceEvent::NodeFinished` gains `reasoning_requested: Option<String>` and
  `reasoning_effective: Option<String>` (REASON-05, D-00b, D-11; Phase 51 plan 09). Migration: name
  both as `None` in a constructing struct-variant literal, or match with `..`.

- **BREAKING:** `PaladinData` (`platform::container::paladin`) gains `reasoning_effort:
  Option<ReasoningEffort>` and `reasoning_fallback: Option<ReasoningFallback>` (REASON-01, D-00e;
  Phase 51 plan 07). Both are `#[serde(default, skip_serializing_if = "Option::is_none")]` and
  `None` in `Default`; stored snapshots still load. Migration: name both fields in a full struct
  literal, or spread `..PaladinData::default()`.

- Phase 48 (base entity rename, ENTITY-03; ADR-0060): `base::service::node_version_service`
  becomes `entity_version_service` and its family becomes `EntityVersion`,
  `EntityVersionMetadata`, `EntityVersionRepository`, `EntityVersionService` and
  `InMemoryEntityVersionRepository`; `VersioningError::NodeNotFound` becomes `EntityNotFound`; the
  record's `node_id` / `node_data` become `entity_id` / `entity_data` (also on `VersionHistory` and
  `VersionComparison`), and `VersioningConfig.max_versions_per_node` becomes
  `max_versions_per_entity`. `EntityVersion` keeps serde read-aliases for the v0.10 keys so stored
  version records still load. The unused `Field`, `CollectionType` / `Item`, `element`,
  `FieldVersionService` and `CollectionVersionService` are retained pending review (D-05); the
  `base` module rustdoc says why.
- Phase 48 (base entity rename, ENTITY-01; ADR-0060): persisted entity JSON is written with the
  new keys and still reads the v0.10 ones. `Entity<T>` stores its payload under `data` (read-alias
  `node`), `ContentItem` and `PromptItem` store their entity under `entity` (read-alias `node`), and
  `EntityVersion` stores `entity_id` / `entity_data`. A document carrying both spellings is
  rejected; a v0.10 binary cannot read v0.11 output. See `MIGRATION.md` 10.1 M-B-12 and 10.4.
- The `cost_estimate`/`total_cost()` rustdoc reserved-note on `ExecutionMetadata` now reads
  "produced by the Treasurer" instead of "no in-tree producer yet" (D-12).
- Phase 44 (legacy clean break, LEGACY-01, LEGACY-02; ADR-0059): `BattalionConfig` gains
  `#[serde(default)] aegis: Aegis`, `with_aegis` and `validate_aegis` (rejects `max_attempts == 0`,
  `Route` and `Custom` handlers, `RetryPredicate::Custom` and zero-length durations, and ignores
  `cache`). The `aegis` rustdoc is the per-pattern contract: a per-attempt timeout, a retry whose
  `max_attempts` counts total attempts, and `Absorb` to continue past a failure. A v0.10
  `BattalionConfig` document carrying a removed key is refused at load, naming the key and its
  `aegis.*` replacement (Phase 46, D-23; `MIGRATION.md` 10.1 M-B-06); a document without them
  loads with `aegis` as `Aegis::default()`. `BattalionConfig::new` arms no timeout. See
  `MIGRATION.md` 10.1 M-B-06 and M-B-07 and the Phase 44 10.2 rows.
- Phase 44 (LEGACY-01; ADR-0059; one-way): `BattalionResult.node_errors` is retyped from
  `Vec<battalion::NodeError>` to `Vec<node_error::NodeError>`, whose element is
  `{ node_id, attempt, transience, source }`. A stored v0.10 document with a non-empty
  `node_errors` no longer deserializes; an empty or absent array still does. See `MIGRATION.md`
  10.1 M-B-08 and 10.4.

### Removed

- Phase 44 (LEGACY-01, LEGACY-02, LEGACY-03; ADR-0059; a clean break with no shim, see `MIGRATION.md`
  10.2): the legacy Battalion `RetryPolicy`, `ErrorStrategy` and `NodeError`; `BattalionConfig`'s
  `timeout_seconds`, `retry_policy` and `error_strategy` fields and its `with_timeout`,
  `with_retry_policy` and `with_error_strategy` builders; `BattalionError::Timeout`;
  `ConclaveError::Timeout`; `ConclaveConfig::timeout_seconds` and `ConclaveConfig::with_timeout`
  (`Conclave::validate` now delegates the timeout and retry-policy checks to `validate_aegis`); and
  `PaladinError::LlmError`, `PaladinError::is_retryable` and `PaladinError::is_terminal`. Use
  `BattalionConfig.aegis`, the structured `node_error::NodeError`, `PaladinError::LlmFailure` and
  `PaladinError::transience()`.
- Phase 48 (ENTITY-01..05; ADR-0060; a clean break with no shim, see `MIGRATION.md` 10.2): the
  generic base wrapper `Node<T>` and `base::entity::node`, replaced by `base::entity::Entity<T>` with
  payload `data`; the `NodeVersion*` family and `base::service::node_version_service`, replaced by
  `EntityVersion*` in `entity_version_service`; the Citadel module's placeholder `PaladinData`,
  `PaladinStatus` and `Paladin` alias, replaced by the real `platform::container::paladin` types
  (`PaladinState.paladin` is the real `Paladin`; the real `PaladinStatus` adds `Reasoning`); and
  `ContentItem.node` / `PromptItem.node`, replaced by `.entity`. Graph items such as `NodeId`,
  `NodeSpec`, `StateNode` and the structured `NodeError` are different and unchanged.

## [0.10.1] - 2026-09-21

Patch release carried by the workspace-wide version bump (0.10.0 -> 0.10.1). No source
change in this crate — see the root `CHANGELOG.md`'s `[0.10.1]` section for the two
release-pipeline defects this patch fixes.

## [0.10.0] - 2026-09-18

### Added
- `Waypoint` (`platform::container::waypoint`), the per-superstep `Battlefield` snapshot type
  written by the new `WarEngine`/`WarGraph` execution path (ENG-01…ENG-08); `WaypointStatus::
  AwaitingInput` carries `{ parleys, responses }` (HITL-01) plus an additive
  `#[serde(default)] fork_of: Option<WaypointId>` field (HITL-03).
- Structured `platform::container::node_error::NodeError`, the typed error consumed by
  `BattalionError::Node` below (FT-FR-02).
- `GarrisonEntry::summary(content)` constructor for system-authored conversation summaries
  (`ConversationRole::System`, `is_summary: true`, RT-FR-12).

### Changed
- `StopReason` gained two new variants, `CallLimit` and `TokenBudget`, and is now
  `#[non_exhaustive]` (RT-FR-04, RT-FR-06).
- `BattalionError` gained a new `Node(NodeError)` variant and is now `#[non_exhaustive]`
  (FT-FR-02).
- `PaladinError` gained a `transience()` method and four new structured variants —
  `LlmFailure { transience, status, provider, message }` (FT-FR-01),
  `GuardrailTripped { rule, target }` (RT-FR-06), `StructuredOutputInvalid { attempts,
  last_error, raw_output }` (RT-FR-19), `ArmamentFailed { tool, reason }` (RT-FR-24) — on the
  already-`#[non_exhaustive]` enum.
- `GarrisonEntry` gained an additive `is_summary: bool` field (`#[serde(default)]`, RT-FR-12);
  the SQLite adapter's `002_add_garrison_is_summary.sql` migration keeps existing rows readable
  as `is_summary == false`. Struct is now `#[non_exhaustive]`.
- `PaladinResult` gained an additive `served_by: Option<String>` field
  (`#[serde(default, skip_serializing_if = "Option::is_none")]`), naming the provider that
  actually served a `FallbackLlmAdapter` call (FT-FR-17). Struct stays constructible
  (deliberately not `#[non_exhaustive]`).

See root `MIGRATION.md` §9.2 for the full X-10 compatibility register, mitigation, and
requirement IDs for each entry above.

## [0.9.0] - 2026-09-01

## [0.8.1-rc.5] - 2026-08-31

## [0.8.1-rc.4] - 2026-08-29

### Added
- Crate-level release artifacts for Epic 4 API stabilization.
- Explicit crate documentation and release-readiness linkage from workspace docs.

### Changed
- Public API stability documentation aligned with `STABLE_API.md` crate-tier policy.

### Fixed
- Crate metadata and README linkage validated for crates.io release preparation.

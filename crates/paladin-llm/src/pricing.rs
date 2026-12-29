//! Pricing decorator — `PricingLlmAdapter` (D-08, D-09; ADR-0052)
//!
//! [`PricingLlmAdapter`](crate::pricing::PricingLlmAdapter) is a stateless `Arc<dyn LlmPort>` decorator apart from its immutable
//! `Arc<PriceTable>` and one process-wide warn-once set — the sibling shape to
//! [`crate::fallback::FallbackLlmAdapter`]. Per ADR-0052, cost is metered at the `LlmPort`
//! boundary on both run paths, so this decorator composes OUTSIDE any `FallbackLlmAdapter`
//! (`Pricing(Fallback(..))`): it prices whatever response was actually served, from that
//! response's own `model` and `usage`, so it prices identically for a single provider, a
//! fallback hop, or a mixed-model graph.
//!
//! A streaming call is priced from the terminal chunk's usage only (Phase 31 contract) against
//! the REQUEST's model string, since [`StreamingResponse`](paladin_ports::output::llm_port::StreamingResponse) carries no model of its own.
//!
//! ## No cross-call state (D-09)
//!
//! The adapter holds only its immutable price table and delegates every identity method
//! (`validate_model`, `get_available_models`, `get_provider_name`, `get_capabilities`)
//! unchanged. `generate` prices `response.model` -- the model that actually SERVED the call,
//! which may differ from the requested model after a `FallbackLlmAdapter` hop (D-05); a
//! stream prices the REQUEST's model, since [`StreamingResponse`](paladin_ports::output::llm_port::StreamingResponse) carries no served-model
//! string of its own. Both paths share one `price_or_warn` so the pricing/warn-once rule
//! cannot diverge between them.
//!
//! ### The price key (gap 1, review CR-02)
//!
//! A provider may report the served model as a dated snapshot of the id that was requested
//! (OpenAI answers `gpt-5.5-pro` with `gpt-5.5-pro-2026-04-23`), while the operator keys
//! `treasurer.pricing` by the id they request. One private rule, used by every path, picks the
//! row: the exact id first; only when it has no row and ends in `-YYYY-MM-DD`, the id with that
//! suffix removed; otherwise no row and `cost: None`. The served id is the one looked up, never
//! the requested id: a fallback hop's usage must not be priced at the requested model's rate.
//! The table itself stays exact and case-sensitive, and nothing here changes which model a
//! request is sent to or what `LlmResponse.model` reports; the rule chooses a price row only.
//!
//! ## Billed errors (G-50-5a)
//!
//! A call the vendor billed but that ended as an `EmptyCompletion` or a `Refusal` carries its
//! usage on the error (`LlmError::billed_usage`). Both paths price that bill as they price a
//! success, through one shared helper: `generate` against the bill's served model, a stream's
//! error item against the request's model. An unpriced model keeps `cost: None` (D-00c).
//!
//! ## Hopped-past bills (G-50-5a remainder (a), plan 50-30)
//!
//! Before it delegates, this decorator installs its pricer on the call's
//! `paladin_ports::output::spend_scope::HOPPED_BILLS` collector (`HoppedBills::install_pricer`).
//! A `FallbackLlmAdapter` inside this decorator records the bill of every billed hop it moves
//! past (a refusal under `hop_on_refusal`) into that collector; the pricer prices the bill
//! against the entry's own model, through the same `price_or_warn`, and the bill is counted into
//! the attempt's spend scope at that hop. So each hop is charged at its own model's rate the
//! moment the chain hops, even if the attempt is cut off while a later hop is in flight. A model
//! with no price row stays `cost: None`. No collector installed: nothing to price.
//!
//! The passes after the inner call are the idempotent safety net: once the inner call returns,
//! `Ok` or `Err`, this decorator prices any entry still at `cost: None` (an entry added with
//! `push`). A stream prices the collector it captured when `generate_stream` was called, once
//! that call returns and again when the stream yields its terminal chunk or an error item
//! (only unpriced entries).

use std::collections::HashSet;
use std::fmt;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, LazyLock, Mutex, PoisonError};

use async_trait::async_trait;
use futures::stream::{Stream, StreamExt};
use paladin_core::platform::container::cost::{Cost, PriceTable};
use paladin_core::platform::container::token_usage::TokenUsage;
use paladin_ports::output::llm_port::{
    LlmError, LlmPort, LlmRequest, LlmResponse, ModelProfile, ProviderCapabilities,
    ReasoningEffort, ReasoningFallback, StreamingResponse,
};
use paladin_ports::output::spend_scope::{HOPPED_BILLS, HoppedBills};

/// The log/trace target every unpriced-model warning is emitted under (D-08).
pub const PRICING_LOG_TARGET: &str = "paladin::pricing";

/// The number of distinct unpriced model names this process will warn about before it starts
/// suppressing further warnings -- bounds memory against an attacker-chosen model string
/// (T-38-07).
const UNPRICED_MODEL_WARNING_CAPACITY: usize = 256;

/// A process-wide, per-model-name warn-once set (D-08): [`UnpricedModelWarnings::should_warn`]
/// answers `true` exactly once per distinct model name, then `false` forever after -- so an
/// unpriced model logs exactly one `warn!` line no matter how many calls follow. Once
/// `capacity` distinct names have been recorded, further NEW names also answer `false`, and one
/// additional "warnings suppressed" line is logged the first time the cap is hit.
struct UnpricedModelWarnings {
    seen: Mutex<HashSet<String>>,
    capacity: usize,
    cap_announced: AtomicBool,
}

impl UnpricedModelWarnings {
    fn new(capacity: usize) -> Self {
        Self {
            seen: Mutex::new(HashSet::new()),
            capacity,
            cap_announced: AtomicBool::new(false),
        }
    }

    /// `true` the first time `model` is seen; `false` on every subsequent call for the same
    /// name, and `false` for any new name once `capacity` distinct names are already held.
    /// Lock poisoning is recovered (`PoisonError::into_inner`) rather than propagated -- this is
    /// library code and must never panic.
    fn should_warn(&self, model: &str) -> bool {
        let mut seen = self.seen.lock().unwrap_or_else(PoisonError::into_inner);
        if seen.contains(model) {
            return false;
        }
        if seen.len() >= self.capacity {
            if !self.cap_announced.swap(true, Ordering::SeqCst) {
                log::warn!(
                    target: PRICING_LOG_TARGET,
                    "unpriced-model warning capacity ({}) reached; further unpriced-model \
                     warnings are suppressed for the remainder of this process",
                    self.capacity
                );
            }
            return false;
        }
        seen.insert(model.to_string());
        true
    }
}

/// The process-wide instance every [`PricingLlmAdapter`] consults (D-08's dedup unit is per
/// process, not per adapter instance).
static UNPRICED_MODEL_WARNINGS: LazyLock<UnpricedModelWarnings> =
    LazyLock::new(|| UnpricedModelWarnings::new(UNPRICED_MODEL_WARNING_CAPACITY));

/// Claim the right to report `model` as unpriced, through the same process-wide warn-once set
/// the settle-time warning uses (MODEL-05, D-08).
///
/// Returns `true` exactly once per distinct model name per process, then `false` forever after.
/// The boot pricing report calls this before logging each model's line, and the settle-time
/// warning draws from the same set, so one unpriced model produces one line across boot and
/// settle: a model reported at boot is not warned about again at settle time, and the reverse.
///
/// Names are compared exactly and case-sensitively, with no normalisation: a dated snapshot id
/// (`gpt-5.5-pro-2026-04-23`) and its undated id (`gpt-5.5-pro`) are two distinct names, each
/// claimed once. An empty name is claimed like any other name.
///
/// The set is bounded at 256 distinct names (T-38-07): once it is full, a further new name
/// returns `false` and one "capacity reached" line is logged, so a boot report that names many
/// distinct models can suppress later settle-time warnings for new ones.
///
/// # Examples
///
/// ```
/// use paladin_llm::pricing::claim_unpriced_model_warning;
///
/// assert!(claim_unpriced_model_warning("doc-example-unpriced-model"));
/// // The same name is never claimed twice, whoever asks.
/// assert!(!claim_unpriced_model_warning("doc-example-unpriced-model"));
/// // Names are exact: a different case is a different name.
/// assert!(claim_unpriced_model_warning("Doc-Example-Unpriced-Model"));
/// ```
#[must_use]
pub fn claim_unpriced_model_warning(model: &str) -> bool {
    UNPRICED_MODEL_WARNINGS.should_warn(model)
}

/// Decorates an `Arc<dyn LlmPort>` with per-call cost pricing (D-09).
///
/// Construct through [`PricingLlmAdapter::new`] or, preferably,
/// [`with_pricing`], which skips installing the decorator entirely when the price table is
/// empty. `Clone` is cheap: both fields are `Arc`s.
#[derive(Clone)]
pub struct PricingLlmAdapter {
    inner: Arc<dyn LlmPort>,
    table: Arc<PriceTable>,
}

impl fmt::Debug for PricingLlmAdapter {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("PricingLlmAdapter")
            .field("inner_provider", &self.inner.get_provider_name())
            .field("currency", &self.table.currency().as_str())
            .field("rows", &self.table.len())
            .finish()
    }
}

impl PricingLlmAdapter {
    /// Wrap `inner` with per-call pricing from `table`.
    pub fn new(inner: Arc<dyn LlmPort>, table: Arc<PriceTable>) -> Self {
        Self { inner, table }
    }

    /// Price `usage` for `model` against `table`, emitting the once-per-model-per-process
    /// `warn!` line (D-08) when unpriced -- never a fabricated zero (D-00c). Shared by
    /// `generate`, the billed-error helper, the `generate_stream` terminal-chunk mapper and both
    /// hop pricers so the pricing/warn-once rule cannot diverge between run paths (D-09). It is
    /// the only place in this module that prices: the row is chosen by [`priced_row_key`], so a
    /// provider-dated served id with no row of its own is priced from its undated row on every
    /// path alike.
    fn price_or_warn(table: &PriceTable, model: &str, usage: &TokenUsage) -> Option<Cost> {
        match priced_row_key(table, model).and_then(|key| table.price(key, usage)) {
            Some(cost) => Some(cost),
            None => {
                if UNPRICED_MODEL_WARNINGS.should_warn(model) {
                    match undated_snapshot(model) {
                        Some(undated) => log::warn!(
                            target: PRICING_LOG_TARGET,
                            "no price configured for model {model:?}; its cost is reported as \
                             unknown until a treasurer.pricing entry is added for {undated:?} \
                             (the undated id; admission and settlement both accept it) or for \
                             {model:?} itself"
                        ),
                        None => log::warn!(
                            target: PRICING_LOG_TARGET,
                            "no price configured for model {model:?}; its cost is reported as \
                             unknown until a treasurer.pricing entry is added for it"
                        ),
                    }
                }
                None
            }
        }
    }

    /// Price a billed-but-failed call's error (G-50-5a) exactly as a success is priced.
    ///
    /// When `err` carries a bill ([`LlmError::billed_usage`]) with no cost yet, its usage is
    /// priced through [`Self::price_or_warn`] against `model` (`None`: the bill's own served
    /// model) -- the same warn-once rule and `cost: None` for an unpriced model (D-00c) -- and
    /// the priced bill is set back on the error ([`LlmError::with_billed_usage`]). Any other
    /// error, or a bill that already carries a cost, is returned unchanged. Shared by `generate`
    /// (priced against the bill's served model, as a success is priced against
    /// `response.model`) and the `generate_stream` error items (also priced against the bill's
    /// model; the request model only when the bill names none), so the two run paths cannot
    /// diverge (D-09).
    fn price_billed_error(table: &PriceTable, model: Option<&str>, err: LlmError) -> LlmError {
        let priced = match err.billed_usage() {
            Some(billed) if billed.cost.is_none() => {
                let model = model.unwrap_or(billed.model.as_str());
                Self::price_or_warn(table, model, &billed.usage)
                    .map(|cost| billed.clone().with_cost(cost))
            }
            _ => None,
        };
        match priced {
            Some(billed) => err.with_billed_usage(billed),
            None => err,
        }
    }

    /// Price every hopped-past bill in `bills` still at `cost: None` (G-50-5a remainder (a),
    /// plan 50-30) against the entry's OWN model through [`Self::price_or_warn`] -- never the
    /// served model's rate (PARITY-06) -- with the same warn-once rule and `cost: None` for an
    /// unpriced model (D-00c). Idempotent: an entry already priced is left as it is.
    fn price_hopped_bills(table: &PriceTable, bills: &HoppedBills) {
        bills.price_unpriced(|bill| Self::price_or_warn(table, &bill.model, &bill.usage));
    }

    /// [`Self::price_hopped_bills`] on the active call's [`HOPPED_BILLS`] collector; a no-op
    /// when none is installed. The after-call safety net (A2-50-32): an idempotent pass over
    /// entries the installed pricer did not price, such as ones added with `push`.
    fn price_active_hopped_bills(table: &PriceTable) {
        let _ = HOPPED_BILLS.try_with(|bills| Self::price_hopped_bills(table, bills));
    }

    /// Install this decorator's hop-bill pricer on `bills` BEFORE the call is delegated (WR-03,
    /// plan 50-32). The pricer prices an entry against the entry's OWN model through
    /// [`Self::price_or_warn`] (PARITY-06, D-15): the same warn-once rule, and `None` for an
    /// unpriced model. With it installed, a bill the chain records at its hop is priced and then
    /// counted into the attempt scope at that moment, rather than only after the whole call
    /// returns. The first pricer installed on a collector wins (the outermost decorator's table).
    fn install_hop_pricer(table: &Arc<PriceTable>, bills: &HoppedBills) {
        let table = Arc::clone(table);
        bills.install_pricer(move |bill| Self::price_or_warn(&table, &bill.model, &bill.usage));
    }
}

/// The undated id of a provider-dated snapshot: `Some(base)` exactly when `model` ends in a
/// hyphen, four ASCII digits, a hyphen, two ASCII digits, a hyphen and two ASCII digits
/// (`-YYYY-MM-DD`) and the `base` before that suffix is non-empty.
///
/// Byte checks only: no calendar validation (a date that does not exist still has the shape),
/// no case folding and no prefix matching, so `gpt-5.5-pro-20260423`, `gpt-5.5-pro-2026-4-23`
/// and `-2026-04-23` are not snapshots. OpenAI answers the pro ids with such ids
/// (`gpt-5.5-pro` -> `gpt-5.5-pro-2026-04-23`, 66-SEED-PROBE.md, measured 2026-12-10).
fn undated_snapshot(model: &str) -> Option<&str> {
    /// `-YYYY-MM-DD`: eleven bytes, hyphens at 0, 5 and 8, ASCII digits everywhere else.
    const SUFFIX_LEN: usize = 11;
    let split = model.len().checked_sub(SUFFIX_LEN)?;
    if split == 0 {
        return None;
    }
    // `get` is `None` when `split` is not a char boundary (the suffix would then hold a
    // non-ASCII byte, which is not a snapshot suffix anyway).
    let (base, suffix) = (model.get(..split)?, model.get(split..)?);
    let shaped = suffix.bytes().enumerate().all(|(at, byte)| match at {
        0 | 5 | 8 => byte == b'-',
        _ => byte.is_ascii_digit(),
    });
    shaped.then_some(base)
}

/// The price-table key `model` is priced under, or `None` when it has no row.
///
/// One rule for every path (generate, billed errors on both paths, a stream's terminal chunk,
/// hopped-past bills): the exact id when it has a row; otherwise, only when the id is a dated
/// snapshot ([`undated_snapshot`]), its undated id when that has a row; otherwise no row. An
/// exact row for the dated id therefore wins over the undated one. The id priced is always the
/// one that SERVED the call, never the requested id, so a fallback hop's usage is never charged
/// at the requested model's rate.
fn priced_row_key<'a>(table: &PriceTable, model: &'a str) -> Option<&'a str> {
    if table.row(model).is_some() {
        return Some(model);
    }
    undated_snapshot(model).filter(|undated| table.row(undated).is_some())
}

/// Wrap `inner` with pricing from `table`, UNLESS `table` is empty -- an operator who never
/// configured `treasurer.pricing` gets `inner` back unchanged (`Arc::ptr_eq` holds), so an empty
/// table installs no extra layer at all.
pub fn with_pricing(inner: Arc<dyn LlmPort>, table: &Arc<PriceTable>) -> Arc<dyn LlmPort> {
    if table.is_empty() {
        return inner;
    }
    Arc::new(PricingLlmAdapter::new(inner, Arc::clone(table)))
}

#[async_trait]
impl LlmPort for PricingLlmAdapter {
    /// Prices the RESERVED response's own `model` and `usage` (D-05, D-09) -- the model that
    /// actually SERVED the call, which may differ from the requested model after a
    /// `FallbackLlmAdapter` hop composed inside this decorator
    /// (`Pricing(Fallback(..))`). The row is the served id's own, or, for a provider-dated
    /// snapshot (`<id>-YYYY-MM-DD`) with no row of its own, the row for `<id>` (gap 1, CR-02);
    /// never the requested id's row, which would mis-charge a fallback hop. `None` when no
    /// price row exists (D-00c).
    ///
    /// Billed errors are priced like successes; other errors pass through untouched. An
    /// `EmptyCompletion` or `Refusal` the vendor billed ([`LlmError::billed_usage`], G-50-5a)
    /// gets its bill's cost from the bill's own served model, through the same warn-once rule,
    /// so an unpriced model keeps `cost: None`.
    async fn generate(&self, request: LlmRequest) -> Result<LlmResponse, LlmError> {
        // WR-03, plan 50-32: the pricer goes onto the call's collector BEFORE the chain runs, so
        // every billed hop it moves past is priced against its own model and counted into the
        // attempt scope at the hop, even when a later hop is cut off by the engine.
        let _ = HOPPED_BILLS.try_with(|bills| Self::install_hop_pricer(&self.table, bills));
        let outcome = self.inner.generate(request).await;
        // G-50-5a remainder (a), plan 50-30: the idempotent safety net -- by now the chain
        // inside has recorded every billed hop it moved past, whichever way the call ended.
        Self::price_active_hopped_bills(&self.table);
        let mut response =
            outcome.map_err(|err| Self::price_billed_error(&self.table, None, err))?;
        response.cost = Self::price_or_warn(&self.table, &response.model, &response.usage);
        Ok(response)
    }

    /// Prices the terminal chunk of the delegated stream from ITS OWN usage against the
    /// request's model (D-09, Phase 31 contract -- `StreamingResponse` carries no served-model
    /// string of its own): a chunk whose `finish_reason.is_some()` and whose `usage` is `Some`
    /// gets [`StreamingResponse::with_cost`] when `price_or_warn` answers `Some`; when
    /// it answers `None`, the model is unpriced and gets exactly one `warn!` line per distinct
    /// model name per process (D-08) -- never a fabricated zero. A terminal chunk with no usage
    /// at all gets no cost and no pricing warning (the execution service already warns about
    /// the missing usage, Phase 31 D-17). Every non-terminal chunk passes through unchanged.
    ///
    /// An `Err` item that carries a bill ([`LlmError::billed_usage`], G-50-5a: a stream that
    /// ended empty or refused) is priced against the BILL's own model -- the hop that billed it,
    /// which a billed error names unlike an `Ok` terminal chunk -- through the helper `generate`
    /// uses for billed errors (the request's model only when the bill names none); an unpriced
    /// model keeps `cost: None` and warns once. Any other `Err` item passes through unchanged.
    async fn generate_stream(
        &self,
        request: LlmRequest,
    ) -> Result<Box<dyn Stream<Item = Result<StreamingResponse, LlmError>> + Send>, LlmError> {
        let model = request.model.clone();
        let table = Arc::clone(&self.table);
        // G-50-5a remainder (a), plan 50-30: the call's collector, captured here because the
        // stream is polled later, possibly from another task.
        let hopped = HOPPED_BILLS.try_with(Clone::clone).ok();
        // WR-03, plan 50-32: install the hop pricer before the chain opens (see `generate`).
        if let Some(bills) = &hopped {
            Self::install_hop_pricer(&table, bills);
        }
        let opened = self.inner.generate_stream(request).await;
        if let Some(bills) = &hopped {
            Self::price_hopped_bills(&table, bills);
        }
        // A billed error the chain returns before any chunk (`AllProvidersFailed` after billed
        // refusals) is priced against its bill's own model -- the hop that answered last, not
        // the request's model.
        let raw = opened.map_err(|err| Self::price_billed_error(&table, None, err))?;
        let priced = Box::into_pin(raw).map(move |item| match item {
            Ok(chunk) => {
                if chunk.finish_reason.is_none() {
                    return Ok(chunk);
                }
                if let Some(bills) = &hopped {
                    Self::price_hopped_bills(&table, bills);
                }
                let Some(usage) = chunk.usage.clone() else {
                    return Ok(chunk);
                };
                Ok(match Self::price_or_warn(&table, &model, &usage) {
                    Some(cost) => chunk.with_cost(cost),
                    None => chunk,
                })
            }
            // G-50-5a / WR-01: a billed error item names the hop that billed it
            // (`BilledUsage::model`), unlike an `Ok` terminal chunk, so it is priced against that
            // model through the helper `generate` uses (D-09) -- after a fallback hop rewrote the
            // request model the request's row would be the wrong rate. Only a bill that names no
            // model falls back to the request's model.
            Err(err) => {
                if let Some(bills) = &hopped {
                    Self::price_hopped_bills(&table, bills);
                }
                let unnamed = err
                    .billed_usage()
                    .filter(|billed| billed.model.is_empty())
                    .map(|_| model.as_str());
                Err(Self::price_billed_error(&table, unnamed, err))
            }
        });
        Ok(Box::new(priced))
    }

    /// Unchanged -- delegates to `inner`.
    async fn validate_model(&self, model: &str) -> Result<bool, LlmError> {
        self.inner.validate_model(model).await
    }

    /// Unchanged -- delegates to `inner`.
    async fn get_available_models(&self) -> Result<Vec<String>, LlmError> {
        self.inner.get_available_models().await
    }

    /// Unchanged -- delegates to `inner`.
    fn get_provider_name(&self) -> &'static str {
        self.inner.get_provider_name()
    }

    /// Unchanged -- delegates to `inner`.
    fn get_capabilities(&self) -> ProviderCapabilities {
        self.inner.get_capabilities()
    }

    /// Unchanged -- delegates to `inner`, so the per-model parameter policy (ADR-0061) is not
    /// silently disabled by this decorator.
    fn model_profile(&self, model: &str) -> Option<ModelProfile> {
        self.inner.model_profile(model)
    }

    /// Unchanged -- delegates to `inner`, so the wrapped adapter's provider defaults reach every
    /// pre-judging gate (D-09): inheriting the trait default would drop them and silently weaken
    /// the build-time check for every agent behind this decorator.
    fn check_reasoning(
        &self,
        model: &str,
        effort: Option<ReasoningEffort>,
        fallback: Option<ReasoningFallback>,
    ) -> Result<(), LlmError> {
        self.inner.check_reasoning(model, effort, fallback)
    }
}

#[cfg(all(test, feature = "mock"))]
mod tests {
    use super::*;
    use crate::fallback::FallbackLlmAdapter;
    use crate::mock::MockLlmAdapter;
    use chrono::Utc;
    use paladin_core::platform::container::cost::{CurrencyCode, PriceRow};
    use paladin_core::platform::container::prompt::{PromptItem, PromptType, UserPrompt};
    use paladin_core::platform::container::token_usage::TokenUsage;
    use paladin_ports::output::llm_port::FinishReason;
    use std::collections::HashMap;
    use uuid::Uuid;

    fn request(model: &str) -> LlmRequest {
        let prompt = PromptItem::new(PromptType::User(UserPrompt {
            query: "quest".to_string(),
            context: None,
        }))
        .unwrap();
        LlmRequest::new(model, prompt)
    }

    fn usd_table() -> Arc<PriceTable> {
        Arc::new(PriceTable::new(CurrencyCode::new("USD").unwrap()).with_row(
            "gpt-4o-mini",
            PriceRow::new(2_500_000_000, 10_000_000_000).unwrap(),
        ))
    }

    async fn collect_stream(adapter: &PricingLlmAdapter, model: &str) -> Vec<StreamingResponse> {
        let stream = adapter.generate_stream(request(model)).await.unwrap();
        Box::into_pin(stream)
            .map(|item| item.unwrap())
            .collect()
            .await
    }

    #[tokio::test]
    async fn priced_terminal_chunk_carries_the_cost() {
        let mock = Arc::new(
            MockLlmAdapter::new()
                .with_response("hi")
                .with_token_usage_struct(TokenUsage::new(1_000, 2_000)),
        );
        let adapter = PricingLlmAdapter::new(mock, usd_table());

        let chunks = collect_stream(&adapter, "gpt-4o-mini").await;
        let terminal = chunks
            .iter()
            .find(|c| c.finish_reason.is_some())
            .expect("a terminal chunk must be produced");
        let cost = terminal
            .cost
            .as_ref()
            .expect("priced model must carry a cost");
        assert_eq!(cost.nanos(), 22_500_000);
        assert_eq!(cost.currency().as_str(), "USD");
    }

    #[tokio::test]
    async fn non_final_chunks_carry_no_cost() {
        let mock = Arc::new(
            MockLlmAdapter::new()
                .with_response("hi")
                .with_token_usage_struct(TokenUsage::new(1_000, 2_000)),
        );
        let adapter = PricingLlmAdapter::new(mock, usd_table());

        let chunks = collect_stream(&adapter, "gpt-4o-mini").await;
        for chunk in chunks.iter().filter(|c| c.finish_reason.is_none()) {
            assert!(
                chunk.cost.is_none(),
                "a non-final chunk must never carry a cost"
            );
        }
    }

    #[tokio::test]
    async fn unpriced_model_leaves_cost_none() {
        let mock = Arc::new(
            MockLlmAdapter::new()
                .with_response("hi")
                .with_token_usage_struct(TokenUsage::new(1_000, 2_000)),
        );
        let adapter = PricingLlmAdapter::new(mock, usd_table());

        let chunks = collect_stream(&adapter, "unpriced-model-pricing-test").await;
        let terminal = chunks
            .iter()
            .find(|c| c.finish_reason.is_some())
            .expect("a terminal chunk must be produced");
        assert!(
            terminal.cost.is_none(),
            "an unpriced model must never carry a cost"
        );
    }

    #[tokio::test]
    async fn terminal_chunk_with_no_usage_gets_no_cost() {
        let mock = Arc::new(
            MockLlmAdapter::new()
                .with_response("hi")
                .with_no_streamed_usage(),
        );
        let adapter = PricingLlmAdapter::new(mock, usd_table());

        let chunks = collect_stream(&adapter, "gpt-4o-mini").await;
        let terminal = chunks
            .iter()
            .find(|c| c.finish_reason.is_some())
            .expect("a terminal chunk must be produced");
        assert!(terminal.usage.is_none());
        assert!(
            terminal.cost.is_none(),
            "a terminal chunk with no usage must never carry a cost"
        );
    }

    #[test]
    fn with_pricing_on_an_empty_table_returns_the_same_arc() {
        let mock: Arc<dyn LlmPort> = Arc::new(MockLlmAdapter::new());
        let empty = Arc::new(PriceTable::new(CurrencyCode::new("USD").unwrap()));

        let wrapped = with_pricing(Arc::clone(&mock), &empty);

        assert!(
            Arc::ptr_eq(&mock, &wrapped),
            "an empty table must install no extra layer"
        );
    }

    #[test]
    fn with_pricing_on_a_non_empty_table_wraps_the_provider() {
        let mock: Arc<dyn LlmPort> = Arc::new(MockLlmAdapter::new());
        let table = usd_table();

        let wrapped = with_pricing(Arc::clone(&mock), &table);

        assert!(
            !Arc::ptr_eq(&mock, &wrapped),
            "a non-empty table must install the decorator"
        );
    }

    /// MODEL-05: a model claimed at boot is not warned again at settle time. Uses `gpt-3.5-turbo`
    /// through the process-wide static; no other test in this binary claims it (D-22).
    #[tokio::test]
    async fn a_model_claimed_at_boot_is_not_warned_again_at_settle() {
        assert!(claim_unpriced_model_warning("gpt-3.5-turbo"));
        let mock = Arc::new(
            MockLlmAdapter::new()
                .with_response("hi")
                .with_token_usage_struct(TokenUsage::new(1_000, 2_000)),
        );
        let adapter = PricingLlmAdapter::new(mock, usd_table());
        let response = adapter.generate(request("gpt-3.5-turbo")).await.unwrap();
        assert!(
            response.cost.is_none(),
            "unpriced stays unknown, never zero"
        );
        assert!(
            !claim_unpriced_model_warning("gpt-3.5-turbo"),
            "settle time and boot share one set; the name is already held"
        );
    }

    /// MODEL-05 precision edge: exact, case-sensitive, no snapshot normalisation.
    #[test]
    fn claim_is_exact_and_case_sensitive() {
        assert!(claim_unpriced_model_warning("gpt-4-32k"));
        assert!(!claim_unpriced_model_warning("gpt-4-32k"));
        assert!(claim_unpriced_model_warning("GPT-4-32K"));
        assert!(claim_unpriced_model_warning("gpt-4-32k "));
        // A dated snapshot and its undated id are distinct keys (RESEARCH Pitfall 6).
        assert!(claim_unpriced_model_warning("gpt-4-turbo-2024-04-09"));
        assert!(claim_unpriced_model_warning("gpt-4-turbo"));
        assert!(!claim_unpriced_model_warning("gpt-4-turbo"));
    }

    /// MODEL-05 empty edge: an empty name is claimed like any other.
    #[test]
    fn an_empty_name_is_claimed_once() {
        assert!(claim_unpriced_model_warning(""));
        assert!(!claim_unpriced_model_warning(""));
    }

    /// MODEL-05 boundary edge, on a small-capacity instance of the same type: the Nth new name
    /// is claimed, the N+1th is not, and the capacity line is announced once.
    #[test]
    fn the_last_slot_is_claimed_and_the_next_name_is_not() {
        let warnings = UnpricedModelWarnings::new(2);
        assert!(warnings.should_warn("one"));
        assert!(
            warnings.should_warn("two"),
            "the capacity-th name is claimed"
        );
        assert!(!warnings.should_warn("three"), "the capacity+1th is not");
        assert!(warnings.cap_announced.load(Ordering::SeqCst));
        assert!(!warnings.should_warn("four"));
        assert!(!warnings.should_warn("one"), "an held name stays false");
        // The real set uses the documented capacity.
        assert_eq!(UNPRICED_MODEL_WARNING_CAPACITY, 256);
    }

    #[test]
    fn unpriced_model_warnings_warns_once_per_model_and_stops_at_capacity() {
        let warnings = UnpricedModelWarnings::new(2);

        assert!(warnings.should_warn("model-a"));
        assert!(
            !warnings.should_warn("model-a"),
            "the same model warns only once"
        );
        assert!(warnings.should_warn("model-b"));
        assert!(
            !warnings.should_warn("model-c"),
            "a third distinct model must be suppressed once capacity (2) is reached"
        );
        assert!(
            !warnings.should_warn("model-a"),
            "an already-seen model stays suppressed after the cap is hit"
        );
    }

    /// A stub `LlmPort` that always serves a FIXED model name and usage, ignoring the
    /// request's own model entirely -- `MockLlmAdapter` echoes `request.model`, so it cannot
    /// express a fallback hop that ends up served by a DIFFERENTLY-named model (D-05).
    struct NamedModelPort {
        model: &'static str,
        usage: TokenUsage,
    }

    #[async_trait]
    impl LlmPort for NamedModelPort {
        async fn generate(&self, request: LlmRequest) -> Result<LlmResponse, LlmError> {
            Ok(LlmResponse {
                id: Uuid::new_v4(),
                request_id: request.id,
                model: self.model.to_string(),
                content: "hi from the backup".to_string(),
                finish_reason: FinishReason::Stop,
                usage: self.usage.clone(),
                cost: None,
                created_at: Utc::now(),
                metadata: HashMap::new(),
                function_call: None,
                reasoning: None,
            })
        }

        async fn generate_stream(
            &self,
            _request: LlmRequest,
        ) -> Result<Box<dyn Stream<Item = Result<StreamingResponse, LlmError>> + Send>, LlmError>
        {
            Err(LlmError::ProcessingError(
                "NamedModelPort does not support streaming".to_string(),
            ))
        }

        async fn validate_model(&self, _model: &str) -> Result<bool, LlmError> {
            Ok(true)
        }

        async fn get_available_models(&self) -> Result<Vec<String>, LlmError> {
            Ok(vec![self.model.to_string()])
        }

        fn get_provider_name(&self) -> &'static str {
            "named-model-stub"
        }

        fn get_capabilities(&self) -> ProviderCapabilities {
            ProviderCapabilities::default()
        }
    }

    /// D-09: `generate` prices the RESPONSE's own served model, not the request's.
    #[tokio::test]
    async fn generate_prices_the_response_model() {
        let mock = Arc::new(
            MockLlmAdapter::new()
                .with_response("hi")
                .with_token_usage_struct(TokenUsage::new(1_000, 2_000)),
        );
        let adapter = PricingLlmAdapter::new(mock, usd_table());

        let response = adapter.generate(request("gpt-4o-mini")).await.unwrap();
        let cost = response.cost.expect("priced model must carry a cost");
        assert_eq!(cost.nanos(), 22_500_000);
        assert_eq!(cost.currency().as_str(), "USD");
    }

    /// D-00c/D-08: an unpriced model's non-streaming call gets `cost: None`, never a
    /// fabricated zero; a fresh `UnpricedModelWarnings` instance still warns exactly once per
    /// distinct model name (the same dedup rule the stream path already proves).
    #[tokio::test]
    async fn generate_unpriced_model_reports_none() {
        let mock = Arc::new(
            MockLlmAdapter::new()
                .with_response("hi")
                .with_token_usage_struct(TokenUsage::new(1_000, 2_000)),
        );
        let adapter = PricingLlmAdapter::new(mock, usd_table());

        let response = adapter
            .generate(request("p38-unpriced-generate"))
            .await
            .unwrap();
        assert!(
            response.cost.is_none(),
            "an unpriced model must never carry a cost"
        );

        let warnings = UnpricedModelWarnings::new(10);
        assert!(warnings.should_warn("p38-unpriced-generate"));
        assert!(
            !warnings.should_warn("p38-unpriced-generate"),
            "the same unpriced model warns only once"
        );
    }

    /// D-09/RESEARCH Open Question 2: composed as `Pricing(Fallback(primary, backup))`, a
    /// call that hops from a failing primary to a backup serving a DIFFERENTLY-named model is
    /// priced against the backup's SERVED model -- or `None` when that model has no row --
    /// never against the originally requested model.
    #[tokio::test]
    async fn prices_the_served_model_after_fallback_hop() {
        let primary: Arc<dyn LlmPort> =
            Arc::new(MockLlmAdapter::new().with_error(LlmError::rate_limited(None)));
        let backup: Arc<dyn LlmPort> = Arc::new(NamedModelPort {
            model: "backup-model",
            usage: TokenUsage::new(100, 0),
        });
        let fallback =
            Arc::new(FallbackLlmAdapter::new(vec![primary, backup]).expect("non-empty chain"));

        let priced_table = Arc::new(
            PriceTable::new(CurrencyCode::new("USD").unwrap())
                .with_row("backup-model", PriceRow::new(1_000_000_000, 0).unwrap()),
        );
        let priced_adapter = PricingLlmAdapter::new(fallback.clone(), priced_table);
        let response = priced_adapter
            .generate(request("originally-requested-model"))
            .await
            .unwrap();
        assert_eq!(response.model, "backup-model");
        let cost = response
            .cost
            .expect("the served model's row must price the call");
        assert_eq!(cost.nanos(), 100_000);
        assert_eq!(cost.currency().as_str(), "USD");

        let unpriced_table = Arc::new(PriceTable::new(CurrencyCode::new("USD").unwrap()));
        let unpriced_adapter = PricingLlmAdapter::new(fallback, unpriced_table);
        let response = unpriced_adapter
            .generate(request("originally-requested-model"))
            .await
            .unwrap();
        assert_eq!(response.model, "backup-model");
        assert!(
            response.cost.is_none(),
            "a served model with no price row must never carry a cost"
        );

        // Gap 1: with the REQUESTED pro id priced, a backup serving another model is still
        // never priced at the requested model's row; its own row or undated row applies.
        fn chain(backup: &'static str) -> Arc<FallbackLlmAdapter> {
            let primary: Arc<dyn LlmPort> =
                Arc::new(MockLlmAdapter::new().with_error(LlmError::rate_limited(None)));
            let backup: Arc<dyn LlmPort> = Arc::new(NamedModelPort {
                model: backup,
                usage: TokenUsage::new(100, 0),
            });
            Arc::new(FallbackLlmAdapter::new(vec![primary, backup]).expect("non-empty chain"))
        }

        // The table prices the requested pro id and nothing the backup serves.
        let adapter = PricingLlmAdapter::new(chain("backup-model"), table_with_the_pro_row());
        let response = adapter.generate(request(PRO_MODEL)).await.unwrap();
        assert_eq!(response.model, "backup-model");
        assert!(
            response.cost.is_none(),
            "the backup is unpriced; the requested model's row must not price it"
        );

        // A dated backup id with only an undated row is priced at the backup's own row.
        let table = Arc::new(
            PriceTable::new(CurrencyCode::new("USD").unwrap())
                .with_row(
                    PRO_MODEL,
                    PriceRow::new(PRO_PROMPT_RATE, PRO_COMPLETION_RATE).unwrap(),
                )
                .with_row("backup-model", PriceRow::new(1_000_000_000, 0).unwrap()),
        );
        let adapter = PricingLlmAdapter::new(chain("backup-model-2026-01-01"), table);
        let response = adapter.generate(request(PRO_MODEL)).await.unwrap();
        assert_eq!(response.model, "backup-model-2026-01-01");
        let cost = response.cost.expect("the backup's undated row prices it");
        assert_eq!(
            cost.nanos(),
            100_000,
            "100 prompt tokens at the backup's rate"
        );
    }

    /// The Kimi served model the billed tracer prices, and its row: 2.5 USD per million input
    /// tokens, 10 USD per million output tokens.
    const BILLED_SERVED_MODEL: &str = "kimi-served-test";

    fn billed_table() -> Arc<PriceTable> {
        Arc::new(PriceTable::new(CurrencyCode::new("USD").unwrap()).with_row(
            BILLED_SERVED_MODEL,
            PriceRow::new(2_500_000_000, 10_000_000_000).unwrap(),
        ))
    }

    /// G-50-5a tracer: a Kimi (compat) call that the vendor billed but answered with no text --
    /// `finish_reason: length`, usage 1_000 / 62_000 / 63_000 and no
    /// `completion_tokens_details`, so the figures hold under either usage semantics -- comes
    /// back through `PricingLlmAdapter::generate` as `Err(EmptyCompletion)` whose bill carries
    /// the Treasurer price of the served model's row, exactly as a success would be priced.
    #[cfg(feature = "kimi")]
    #[tokio::test]
    async fn priced_billed_empty_completion_carries_its_cost() {
        use crate::kimi::adapter::KIMI_DEFAULT_MODEL;
        use crate::kimi::{KimiAdapter, KimiConfig};
        use serde_json::json;

        let mut server = mockito::Server::new_async().await;
        server
            .mock("POST", mockito::Matcher::Any)
            .with_status(200)
            .with_header("content-type", "application/json")
            .with_body(
                json!({
                    "id": "cmpl-1",
                    "model": BILLED_SERVED_MODEL,
                    "choices": [{
                        "index": 0,
                        "message": {"role": "assistant", "content": ""},
                        "finish_reason": "length"
                    }],
                    "usage": {
                        "prompt_tokens": 1_000,
                        "completion_tokens": 62_000,
                        "total_tokens": 63_000
                    }
                })
                .to_string(),
            )
            .create_async()
            .await;
        let kimi: Arc<dyn LlmPort> = Arc::new(
            KimiAdapter::new(
                KimiConfig::new("test-key".to_string(), KIMI_DEFAULT_MODEL.to_string())
                    .with_base_url(server.url()),
            )
            .unwrap(),
        );

        let table = billed_table();
        let adapter = PricingLlmAdapter::new(Arc::clone(&kimi), Arc::clone(&table));
        let err = adapter
            .generate(request(KIMI_DEFAULT_MODEL))
            .await
            .expect_err("an empty length completion is an error");
        assert!(
            matches!(err, LlmError::EmptyCompletion { .. }),
            "expected EmptyCompletion, got {err:?}"
        );
        let billed = err
            .billed_usage()
            .expect("a billed empty completion carries its usage");
        assert_eq!(billed.model, BILLED_SERVED_MODEL);
        assert_eq!(billed.usage.total_tokens, 63_000);
        let expected = table
            .price(BILLED_SERVED_MODEL, &billed.usage)
            .expect("the served model has a row");
        // 1_000 * 2.5 USD/M + 62_000 * 10 USD/M = 0.0025 + 0.62 USD.
        assert_eq!(expected.nanos(), 622_500_000);
        assert_eq!(billed.cost.as_ref(), Some(&expected));

        // An unpriced served model: the same error and bill, with `cost: None` (D-00c).
        let unpriced = PricingLlmAdapter::new(
            kimi,
            Arc::new(
                PriceTable::new(CurrencyCode::new("USD").unwrap())
                    .with_row("some-other-model", PriceRow::new(1, 1).unwrap()),
            ),
        );
        let err = unpriced
            .generate(request(KIMI_DEFAULT_MODEL))
            .await
            .expect_err("an empty length completion is an error");
        let billed = err
            .billed_usage()
            .expect("an unpriced bill still carries its usage");
        assert_eq!(billed.usage.total_tokens, 63_000);
        assert_eq!(
            billed.cost, None,
            "an unpriced model must never carry a cost"
        );
    }

    /// G-50-5a: an error the vendor did not bill passes through `generate` unchanged, and a
    /// billed error on an unpriced model keeps `cost: None`.
    #[tokio::test]
    async fn unbilled_and_unpriced_errors_pass_through_generate() {
        let mock = Arc::new(MockLlmAdapter::new().with_error(LlmError::empty_completion("x")));
        let adapter = PricingLlmAdapter::new(mock, billed_table());
        let err = adapter.generate(request("gpt-4o-mini")).await.unwrap_err();
        assert!(
            matches!(&err, LlmError::EmptyCompletion { detail, .. } if detail == "x"),
            "got {err:?}"
        );
        assert_eq!(err.billed_usage(), None, "nothing billed, nothing priced");

        let mock = Arc::new(MockLlmAdapter::new().with_error(LlmError::rate_limited(None)));
        let adapter = PricingLlmAdapter::new(mock, billed_table());
        let err = adapter.generate(request("gpt-4o-mini")).await.unwrap_err();
        assert!(
            matches!(err, LlmError::RateLimitExceeded { .. }),
            "got {err:?}"
        );

        let bill = paladin_ports::output::llm_port::BilledUsage::new(
            "p50-27-unpriced-billed",
            TokenUsage::new(10, 20),
        );
        let billed = LlmError::empty_completion("x").with_billed_usage(bill.clone());
        let mock = Arc::new(MockLlmAdapter::new().with_error(billed));
        let adapter = PricingLlmAdapter::new(mock, billed_table());
        let err = adapter.generate(request("gpt-4o-mini")).await.unwrap_err();
        assert_eq!(
            err.billed_usage(),
            Some(&bill),
            "an unpriced bill is returned exactly as it came"
        );
    }

    /// G-50-5a / D-09 / WR-01: a stream's billed `Err` item is priced against the BILL's own
    /// model (the hop that billed it, as `generate` prices it), not the request's model, so a
    /// fallback-served stream is not mispriced; an empty bill model falls back to the request's
    /// model; an unpriced bill model leaves `cost: None`; deltas already yielded and unbilled
    /// errors are untouched.
    #[tokio::test]
    async fn priced_billed_stream_error_carries_its_cost() {
        use paladin_ports::output::llm_port::BilledUsage;

        let billed = |model: &str| {
            LlmError::empty_completion("finish_reason=stop with empty content")
                .with_billed_usage(BilledUsage::new(model, TokenUsage::new(1_000, 2_000)))
        };
        let items = |adapter: PricingLlmAdapter, model: &'static str| async move {
            let stream = adapter.generate_stream(request(model)).await.unwrap();
            Box::into_pin(stream).collect::<Vec<_>>().await
        };

        // The bill names `gpt-4o-mini`; the request names a model with no row. The bill's own model
        // is what is priced.
        let mock = Arc::new(
            MockLlmAdapter::new()
                .with_stream_items(vec![Ok("partial".to_string()), Err(billed("gpt-4o-mini"))]),
        );
        let got = items(
            PricingLlmAdapter::new(mock, usd_table()),
            "p50-request-model-not-in-table",
        )
        .await;
        assert_eq!(got.len(), 2);
        let first = got[0].as_ref().expect("the delta is yielded unchanged");
        assert_eq!(first.delta, "partial");
        assert!(first.cost.is_none());
        let err = got[1].as_ref().expect_err("the terminal item is the error");
        let bill = err.billed_usage().expect("the bill survives pricing");
        assert_eq!(bill.usage.total_tokens, 3_000);
        let cost = bill
            .cost
            .as_ref()
            .expect("priced against the bill model's row");
        assert_eq!(cost.nanos(), 22_500_000);
        assert_eq!(cost.currency().as_str(), "USD");

        // The request's model has a row, the bill's model does not: the bill stays unpriced
        // rather than being charged at the request model's rate (WR-01).
        let mock =
            Arc::new(MockLlmAdapter::new().with_stream_items(vec![Err(billed("bill-model-x"))]));
        let got = items(PricingLlmAdapter::new(mock, usd_table()), "gpt-4o-mini").await;
        let err = got[0].as_ref().expect_err("the item is the error");
        assert_eq!(
            err.billed_usage().map(|bill| bill.cost.clone()),
            Some(None),
            "an unpriced bill model must never carry a cost"
        );

        // A bill that names no model is priced at the request's model.
        let mock = Arc::new(MockLlmAdapter::new().with_stream_items(vec![Err(billed(""))]));
        let got = items(PricingLlmAdapter::new(mock, usd_table()), "gpt-4o-mini").await;
        let err = got[0].as_ref().expect_err("the item is the error");
        assert_eq!(
            err.billed_usage()
                .and_then(|bill| bill.cost.as_ref())
                .map(Cost::nanos),
            Some(22_500_000),
            "an empty bill model falls back to the request model"
        );

        let mock = Arc::new(
            MockLlmAdapter::new()
                .with_stream_items(vec![Err(LlmError::NetworkError("reset".to_string()))]),
        );
        let got = items(PricingLlmAdapter::new(mock, usd_table()), "gpt-4o-mini").await;
        assert!(
            matches!(&got[0], Err(LlmError::NetworkError(msg)) if msg == "reset"),
            "an unbilled error passes through unchanged, got {:?}",
            got[0]
        );
    }

    /// D-09: identity methods are unchanged pass-throughs to the inner port.
    #[tokio::test]
    async fn pricing_is_transparent() {
        let mock = Arc::new(MockLlmAdapter::new());
        let adapter = PricingLlmAdapter::new(Arc::clone(&mock) as Arc<dyn LlmPort>, usd_table());

        assert_eq!(adapter.get_provider_name(), mock.get_provider_name());
        assert_eq!(
            adapter.get_capabilities().supports_streaming,
            mock.get_capabilities().supports_streaming
        );
        assert_eq!(
            adapter.validate_model("gpt-4o-mini").await.unwrap(),
            mock.validate_model("gpt-4o-mini").await.unwrap()
        );
        assert_eq!(
            adapter.get_available_models().await.unwrap(),
            mock.get_available_models().await.unwrap()
        );
    }

    use crate::fallback::test_support::ProfiledStubPort;
    use paladin_ports::output::llm_port::ParamSupport;

    fn sample_profile() -> ModelProfile {
        ModelProfile::new()
            .with_temperature(ParamSupport::Fixed(1.0))
            .with_context_window(128_000)
            .with_verified_on("2026-10-15")
    }

    /// ADR-0061 / Pitfall 4: the pricing decorator forwards `model_profile` to its inner port and
    /// passes the model string through unchanged.
    #[test]
    fn pricing_forwards_model_profile() {
        let stub = Arc::new(ProfiledStubPort::new("stub", "m", Some(sample_profile())));
        let adapter = PricingLlmAdapter::new(stub.clone(), usd_table());

        assert_eq!(adapter.model_profile("m"), Some(sample_profile()));
        assert_eq!(adapter.model_profile("other"), None);
        assert_eq!(stub.asked(), vec!["m".to_string(), "other".to_string()]);
    }

    /// ADR-0061 / Pitfall 4: the production composition `Pricing(Cadence(provider))` returns the
    /// provider's own profile, so the policy cannot be silently disabled by the decorators.
    #[test]
    fn pricing_over_cadence_forwards_model_profile() {
        use crate::cadence::{CadenceSettings, CadenceWiring, with_cadence};
        use paladin_ports::output::cadence_port::CadencePolicy;
        use paladin_storage::cadence::InMemoryCadence;

        let stub: Arc<dyn LlmPort> =
            Arc::new(ProfiledStubPort::new("stub", "m", Some(sample_profile())));
        let wiring = CadenceWiring::new(
            Arc::new(InMemoryCadence::new(CadencePolicy::default())),
            CadenceSettings::default(),
        );
        let cadence = with_cadence(stub, Some(&wiring));
        let composed = with_pricing(cadence, &usd_table());

        assert_eq!(composed.model_profile("m"), Some(sample_profile()));
        assert_eq!(composed.model_profile("unknown"), None);
    }

    /// D-09, T-51-52: the pricing decorator forwards `check_reasoning` to its inner port --
    /// verdict and question both unchanged -- so the wrapped adapter's provider defaults reach
    /// every pre-judging gate instead of the trait default's.
    #[test]
    fn pricing_forwards_check_reasoning() {
        use crate::test_support::CheckVerdictPort;
        use paladin_ports::output::llm_port::{ReasoningEffort, ReasoningFallback};

        let refusing = Arc::new(CheckVerdictPort::refusing("scripted refusal"));
        let adapter = PricingLlmAdapter::new(refusing.clone(), usd_table());
        let error = adapter
            .check_reasoning(
                "m",
                Some(ReasoningEffort::Medium),
                Some(ReasoningFallback::NearestLower),
            )
            .expect_err("the inner port's refusal is the decorator's");
        assert!(
            matches!(&error, LlmError::UnsupportedParameter { reason, provider, model, .. }
                if reason == "scripted refusal" && provider == "check-stub" && model == "m"),
            "{error:?}"
        );
        assert_eq!(
            refusing.asked(),
            vec![(
                "m".to_string(),
                Some(ReasoningEffort::Medium),
                Some(ReasoningFallback::NearestLower)
            )]
        );

        // The trait default would have refused a profile-less port; the forwarded verdict admits.
        let admitting = Arc::new(CheckVerdictPort::admitting());
        let adapter = PricingLlmAdapter::new(admitting.clone(), usd_table());
        assert!(
            adapter
                .check_reasoning("m", Some(ReasoningEffort::High), None)
                .is_ok()
        );
        assert_eq!(
            admitting.asked(),
            vec![("m".to_string(), Some(ReasoningEffort::High), None)]
        );
    }

    /// D-09, T-51-52: the production composition `Pricing(Cadence(adapter))` returns the
    /// adapter's own verdict.
    #[test]
    fn pricing_over_cadence_forwards_check_reasoning() {
        use crate::cadence::{CadenceSettings, CadenceWiring, with_cadence};
        use crate::test_support::CheckVerdictPort;
        use paladin_ports::output::cadence_port::CadencePolicy;
        use paladin_ports::output::llm_port::ReasoningEffort;
        use paladin_storage::cadence::InMemoryCadence;

        let wiring = CadenceWiring::new(
            Arc::new(InMemoryCadence::new(CadencePolicy::default())),
            CadenceSettings::default(),
        );

        let refusing = Arc::new(CheckVerdictPort::refusing("scripted refusal"));
        let cadence = with_cadence(refusing.clone() as Arc<dyn LlmPort>, Some(&wiring));
        let composed = with_pricing(cadence, &usd_table());
        let error = composed
            .check_reasoning("m", Some(ReasoningEffort::Low), None)
            .expect_err("the adapter's refusal survives both decorators");
        assert!(
            matches!(&error, LlmError::UnsupportedParameter { reason, .. }
                if reason == "scripted refusal"),
            "{error:?}"
        );
        assert_eq!(
            refusing.asked(),
            vec![("m".to_string(), Some(ReasoningEffort::Low), None)]
        );

        let admitting = Arc::new(CheckVerdictPort::admitting());
        let cadence = with_cadence(admitting.clone() as Arc<dyn LlmPort>, Some(&wiring));
        let composed = with_pricing(cadence, &usd_table());
        assert!(
            composed
                .check_reasoning("m", Some(ReasoningEffort::Low), None)
                .is_ok()
        );
        assert_eq!(admitting.asked().len(), 1);
    }

    // ---- G-50-5a remainder (a), plan 50-30 ----

    /// `m1` and `m2` priced at different rates, so a hop priced at the served model's rate
    /// would show.
    fn two_model_table() -> Arc<PriceTable> {
        Arc::new(
            PriceTable::new(CurrencyCode::new("USD").unwrap())
                .with_row("m1", PriceRow::new(3_000_000_000, 15_000_000_000).unwrap())
                .with_row("m2", PriceRow::new(2_500_000_000, 10_000_000_000).unwrap()),
        )
    }

    /// `Pricing(Fallback[m1 refuses after billing, m2 answers].hop_on_refusal(true))`.
    fn hop_chain(second: MockLlmAdapter, table: Arc<PriceTable>) -> PricingLlmAdapter {
        use crate::fallback::FallbackStep;
        use paladin_ports::output::llm_port::BilledUsage;

        let first = MockLlmAdapter::new().with_provider_name("hop1").with_error(
            LlmError::refusal("hop1", "m1", "I can't help with that.")
                .with_billed_usage(BilledUsage::new("m1", TokenUsage::new(1_000, 40))),
        );
        let chain = FallbackLlmAdapter::from_steps(vec![
            FallbackStep::new(Arc::new(first) as Arc<dyn LlmPort>, "m1"),
            FallbackStep::new(Arc::new(second) as Arc<dyn LlmPort>, "m2"),
        ])
        .unwrap()
        .hop_on_refusal(true);
        PricingLlmAdapter::new(Arc::new(chain), table)
    }

    /// Each hopped-past bill is priced against its OWN model (`m1`), not the served model
    /// (`m2`), on `generate` and on `generate_stream`; an unpriced model keeps `cost: None`.
    #[tokio::test]
    async fn hopped_bills_are_priced_against_their_own_model() {
        use paladin_ports::output::spend_scope::{HOPPED_BILLS, HoppedBills};

        let table = two_model_table();
        let own = table.price("m1", &TokenUsage::new(1_000, 40)).unwrap();
        let at_served_rate = table.price("m2", &TokenUsage::new(1_000, 40)).unwrap();
        assert_ne!(own, at_served_rate, "the two rates differ");

        let answer = || {
            MockLlmAdapter::new()
                .with_provider_name("hop2")
                .with_response("served")
                .with_token_usage_struct(TokenUsage::new(10, 20))
        };

        let bills = HoppedBills::new();
        let adapter = hop_chain(answer(), Arc::clone(&table));
        let response = HOPPED_BILLS
            .scope(bills.clone(), adapter.generate(request("m2")))
            .await
            .unwrap();
        assert_eq!(response.model, "m2");
        let taken = bills.take();
        assert_eq!(taken.len(), 1);
        assert_eq!(taken[0].model, "m1");
        assert_eq!(
            taken[0].cost,
            Some(own.clone()),
            "generate: priced at m1's rate"
        );

        let bills = HoppedBills::new();
        let adapter = hop_chain(answer(), Arc::clone(&table));
        let stream = HOPPED_BILLS
            .scope(bills.clone(), adapter.generate_stream(request("m2")))
            .await
            .unwrap();
        let items: Vec<_> = Box::into_pin(stream).collect().await;
        assert!(items.iter().all(Result::is_ok));
        let taken = bills.take();
        assert_eq!(taken.len(), 1);
        assert_eq!(
            taken[0].cost,
            Some(own),
            "generate_stream: priced at m1's rate"
        );

        // An unpriced hop model keeps `cost: None` (D-00c).
        let only_m2 = Arc::new(
            PriceTable::new(CurrencyCode::new("USD").unwrap())
                .with_row("m2", PriceRow::new(2_500_000_000, 10_000_000_000).unwrap()),
        );
        let bills = HoppedBills::new();
        let adapter = hop_chain(answer(), only_m2);
        HOPPED_BILLS
            .scope(bills.clone(), adapter.generate(request("m2")))
            .await
            .unwrap();
        let taken = bills.take();
        assert_eq!(taken.len(), 1);
        assert_eq!(taken[0].cost, None, "m1 is unpriced here");
    }

    /// WR-03 (plan 50-32): a hopped-past bill is priced against its own model and counted into
    /// the active attempt scope AT THE HOP. `generate`: hop 2 never answers, the attempt is cut
    /// by a deadline, and the scope already holds hop 1's bill priced at `m1`'s rate.
    /// `generate_stream`: the bill reaches the scope priced, not unpriced.
    #[tokio::test(start_paused = true)]
    async fn hop_bills_are_priced_and_counted_at_the_hop() {
        use paladin_ports::output::spend_scope::{ATTEMPT_SPEND, SpendScope};
        use std::time::Duration;

        let table = two_model_table();
        let u1 = TokenUsage::new(1_000, 40);
        let c1 = table.price("m1", &u1).unwrap();

        let stalled = MockLlmAdapter::new()
            .with_provider_name("hop2")
            .with_response("never served")
            .with_delay(Duration::from_secs(3_600));
        let adapter = hop_chain(stalled, Arc::clone(&table));
        let scope = SpendScope::new();
        let cut = tokio::time::timeout(
            Duration::from_millis(500),
            ATTEMPT_SPEND.scope(
                scope.clone(),
                HOPPED_BILLS.scope(HoppedBills::new(), adapter.generate(request("m2"))),
            ),
        )
        .await;
        assert!(cut.is_err(), "the attempt was dropped mid-call");
        let spend = scope.snapshot();
        assert_eq!(spend.calls(), 1, "hop 1's bill is already counted");
        assert_eq!(spend.usage(), &u1);
        assert_eq!(spend.cost(), Some(c1.clone()), "priced at m1's own rate");

        let answer = MockLlmAdapter::new()
            .with_provider_name("hop2")
            .with_response("served")
            .with_token_usage_struct(TokenUsage::new(10, 20));
        let adapter = hop_chain(answer, Arc::clone(&table));
        let scope = SpendScope::new();
        let stream = ATTEMPT_SPEND
            .scope(
                scope.clone(),
                HOPPED_BILLS.scope(HoppedBills::new(), adapter.generate_stream(request("m2"))),
            )
            .await
            .unwrap();
        let items: Vec<_> = Box::into_pin(stream).collect().await;
        assert!(items.iter().all(Result::is_ok));
        let spend = scope.snapshot();
        assert_eq!(spend.calls(), 1, "the hop bill was counted when recorded");
        assert_eq!(spend.usage(), &u1);
        assert_eq!(
            spend.cost(),
            Some(c1),
            "and it was priced when it was recorded"
        );
    }

    // ---- Phase 66 plan 09: pro-tier pricing, proved and not extended (D-05, D-19) ----

    /// The pro-tier model these tests call: a Responses-wire id (`OpenAIAdapter` sends it over
    /// `POST /responses`). The figures below are synthetic test fixtures, not vendor prices:
    /// real prices are owner-attested only (D-08).
    const PRO_MODEL: &str = "gpt-5.5-pro";
    /// The id OpenAI actually reports as the served model for a `gpt-5.5-pro` request: a dated
    /// snapshot (66-SEED-PROBE.md P-01, measured 2026-12-10). The operator's price row is keyed
    /// by the id they request, not by this one (gap 1, review CR-02).
    const PRO_SERVED: &str = "gpt-5.5-pro-2026-04-23";
    /// Synthetic test rate, nano-currency per million prompt tokens.
    const PRO_PROMPT_RATE: i64 = 5_000_000_000;
    /// Synthetic test rate, nano-currency per million completion tokens.
    const PRO_COMPLETION_RATE: i64 = 30_000_000_000;

    /// A table that prices `gpt-4o-mini` only, so the pro id has no row.
    fn table_without_the_pro_row() -> Arc<PriceTable> {
        usd_table()
    }

    /// A table that also carries a synthetic row for the pro id.
    fn table_with_the_pro_row() -> Arc<PriceTable> {
        Arc::new(PriceTable::new(CurrencyCode::new("USD").unwrap()).with_row(
            PRO_MODEL,
            PriceRow::new(PRO_PROMPT_RATE, PRO_COMPLETION_RATE).unwrap(),
        ))
    }

    /// The nano-currency cost of `prompt` prompt and `completion` completion tokens at the
    /// synthetic row, computed here from the row's own rates (reasoning tokens are a sub-count
    /// of completion and priced at the completion rate, so they add nothing on top).
    fn expected_pro_nanos(prompt: i64, completion: i64) -> i64 {
        (prompt * PRO_PROMPT_RATE + completion * PRO_COMPLETION_RATE) / 1_000_000
    }

    /// A real `OpenAIAdapter` whose `/responses` mock answers one `completed` body (81 in, 1035
    /// out of which 832 reasoning), so the usage the decorator prices is what the adapter mapped.
    #[cfg(feature = "openai")]
    async fn pro_adapter_over_a_completed_responses_body(
        server: &mut mockito::Server,
    ) -> (Arc<dyn LlmPort>, mockito::Mock) {
        use serde_json::json;

        let mock = server
            .mock("POST", "/responses")
            .with_status(200)
            .with_header("content-type", "application/json")
            .with_body(
                json!({
                    "id": "resp_1",
                    "object": "response",
                    "status": "completed",
                    "model": PRO_SERVED,
                    "output": [
                        {"type": "reasoning", "summary": []},
                        {"type": "message", "role": "assistant", "content": [
                            {"type": "output_text", "text": "Hello"}
                        ]}
                    ],
                    "usage": {
                        "input_tokens": 81,
                        "output_tokens": 1035,
                        "output_tokens_details": {"reasoning_tokens": 832},
                        "total_tokens": 1116
                    }
                })
                .to_string(),
            )
            .expect(1)
            .create_async()
            .await;
        (pro_adapter_at(&server.url()), mock)
    }

    /// A real `OpenAIAdapter` for the pro id pointed at `base_url`, with no retry so each mock
    /// is asked once.
    #[cfg(feature = "openai")]
    fn pro_adapter_at(base_url: &str) -> Arc<dyn LlmPort> {
        use crate::openai::{OpenAIAdapter, OpenAIConfig};

        let mut config = OpenAIConfig::new("sk-test-key".to_string(), PRO_MODEL.to_string());
        config.base_url = base_url.to_string();
        config.timeout_seconds = 5;
        config.max_retries = 0;
        Arc::new(OpenAIAdapter::new(config).expect("the test config builds an adapter"))
    }

    /// A `/responses` mock answering one buffered body (`failed` or otherwise) as JSON.
    #[cfg(feature = "openai")]
    async fn responses_json_mock(
        server: &mut mockito::Server,
        body: serde_json::Value,
    ) -> mockito::Mock {
        server
            .mock("POST", "/responses")
            .with_status(200)
            .with_header("content-type", "application/json")
            .with_body(body.to_string())
            .expect(1)
            .create_async()
            .await
    }

    /// A `/responses` mock answering `events` (each a full event object carrying its `type`) as
    /// one event stream.
    #[cfg(feature = "openai")]
    async fn responses_stream_mock(
        server: &mut mockito::Server,
        events: Vec<serde_json::Value>,
    ) -> mockito::Mock {
        let body: String = events
            .iter()
            .map(|data| {
                let kind = data["type"].as_str().unwrap_or("unknown");
                format!("event: {kind}\ndata: {data}\n\n")
            })
            .collect();
        server
            .mock("POST", "/responses")
            .with_status(200)
            .with_header("content-type", "text/event-stream")
            .with_body(body)
            .expect(1)
            .create_async()
            .await
    }

    /// D-05: a library caller who wraps the adapter directly with a table that has no row for
    /// the pro id is NOT refused. The call succeeds over the Responses wire with `cost: None`,
    /// and the unpriced-model warning is emitted once per distinct model. (The refusal belongs
    /// to Treasurer admission, not to the adapter; plan 66-12 documents who is and is not
    /// refused.)
    #[cfg(feature = "openai")]
    #[tokio::test]
    async fn an_adapter_direct_pro_call_without_a_price_row_is_answered_with_no_cost() {
        let mut server = mockito::Server::new_async().await;
        let (inner, responses) = pro_adapter_over_a_completed_responses_body(&mut server).await;
        let adapter = PricingLlmAdapter::new(inner, table_without_the_pro_row());

        let response = adapter
            .generate(request(PRO_MODEL))
            .await
            .expect("an unpriced pro call is answered, not refused");

        responses.assert_async().await;
        assert_eq!(response.content, "Hello");
        assert_eq!(response.usage.prompt_tokens, 81);
        assert_eq!(response.usage.completion_tokens, 1035);
        assert!(
            response.cost.is_none(),
            "an unpriced pro model must never carry a cost"
        );

        // The decorator went through `price_or_warn` for the SERVED id, so the process-wide
        // warn-once set has already seen it: a further `should_warn` answers false.
        assert_eq!(response.model, PRO_SERVED);
        assert!(
            !UNPRICED_MODEL_WARNINGS.should_warn(PRO_SERVED),
            "the call already consumed the one warning for the served id"
        );
        // And a fresh set shows the once-per-distinct-model rule itself.
        let warnings = UnpricedModelWarnings::new(10);
        assert!(warnings.should_warn(PRO_MODEL));
        assert!(
            !warnings.should_warn(PRO_MODEL),
            "the same unpriced model warns only once"
        );
        assert!(
            warnings.should_warn("gpt-5.4-pro"),
            "a different model gets its own warning"
        );
    }

    /// With a row for the pro id the same call is costed from that row, from the usage mapped
    /// once: reasoning tokens are a sub-count of the 1035 completion tokens and are not added
    /// again.
    #[cfg(feature = "openai")]
    #[tokio::test]
    async fn a_priced_pro_call_is_costed_once() {
        let mut server = mockito::Server::new_async().await;
        let (inner, responses) = pro_adapter_over_a_completed_responses_body(&mut server).await;
        let adapter = PricingLlmAdapter::new(inner, table_with_the_pro_row());

        let response = adapter.generate(request(PRO_MODEL)).await.unwrap();

        responses.assert_async().await;
        assert_eq!(
            response.model, PRO_SERVED,
            "the response still reports the served snapshot id; only the price row differs"
        );
        let cost = response.cost.expect("a priced pro model carries a cost");
        assert_eq!(cost.currency().as_str(), "USD");
        assert_eq!(
            cost.nanos(),
            expected_pro_nanos(81, 1035),
            "81 prompt and 1035 completion tokens, reasoning counted once inside completion"
        );
        // Not the double-count a reasoning count added on top of completion would give.
        assert_ne!(cost.nanos(), expected_pro_nanos(81, 1035 + 832));
    }

    /// RESP-04 at the pricing layer: a `PostSendFailure` carrying a bill is priced once by the
    /// decorator, and pricing the result again leaves the figure unchanged.
    #[tokio::test]
    async fn a_billed_post_send_failure_is_priced_once() {
        let failure = LlmError::post_send_failure("openai", PRO_MODEL, "response body ended early")
            .with_billed_usage(paladin_ports::output::llm_port::BilledUsage::new(
                PRO_MODEL,
                TokenUsage::new(10, 20),
            ));
        let mock = Arc::new(MockLlmAdapter::new().with_error(failure));
        let table = table_with_the_pro_row();
        let adapter = PricingLlmAdapter::new(mock, Arc::clone(&table));

        let err = adapter
            .generate(request(PRO_MODEL))
            .await
            .expect_err("the inner call failed after the send");
        assert!(
            matches!(err, LlmError::PostSendFailure { .. }),
            "expected PostSendFailure, got {err:?}"
        );
        let billed = err.billed_usage().expect("the bill survives the decorator");
        assert_eq!(billed.model, PRO_MODEL);
        let expected = expected_pro_nanos(10, 20);
        assert_eq!(
            billed.cost.as_ref().map(Cost::nanos),
            Some(expected),
            "priced from the row, once"
        );

        // Pricing the already-priced error again changes nothing.
        let again = PricingLlmAdapter::price_billed_error(&table, None, err);
        let billed_again = again.billed_usage().expect("the bill is still attached");
        assert_eq!(billed_again.cost.as_ref().map(Cost::nanos), Some(expected));
        assert_eq!(billed_again.usage.total_tokens, 30);
    }

    /// The pro usage the stream and failed-body fixtures report: 81 in, 1035 out, 832 of the
    /// output being reasoning (a sub-count of completion).
    #[cfg(feature = "openai")]
    fn pro_usage_json() -> serde_json::Value {
        serde_json::json!({
            "input_tokens": 81,
            "output_tokens": 1035,
            "output_tokens_details": {"reasoning_tokens": 832},
            "total_tokens": 1116
        })
    }

    /// Gap 1 on the stream: the terminal `response.completed` names the dated served id, the
    /// request names `gpt-5.5-pro`, and the terminal chunk is priced from the `gpt-5.5-pro` row
    /// -- the same figure the buffered call settles for equal usage.
    #[cfg(feature = "openai")]
    #[tokio::test]
    async fn a_streamed_pro_call_is_priced_like_the_buffered_one() {
        use serde_json::json;

        let mut server = mockito::Server::new_async().await;
        let mock = responses_stream_mock(
            &mut server,
            vec![
                json!({"type": "response.output_text.delta", "output_index": 0, "delta": "Hello"}),
                json!({"type": "response.completed", "response": {
                    "status": "completed",
                    "model": PRO_SERVED,
                    "output": [],
                    "usage": pro_usage_json()
                }}),
            ],
        )
        .await;
        let adapter =
            PricingLlmAdapter::new(pro_adapter_at(&server.url()), table_with_the_pro_row());

        let stream = adapter.generate_stream(request(PRO_MODEL)).await.unwrap();
        let items: Vec<_> = Box::into_pin(stream).collect().await;
        mock.assert_async().await;
        let terminal = items
            .iter()
            .filter_map(|item| item.as_ref().ok())
            .find(|chunk| chunk.finish_reason.is_some())
            .expect("the stream ends in a terminal chunk");
        let streamed = terminal
            .cost
            .as_ref()
            .expect("the streamed pro call is priced");
        assert_eq!(streamed.nanos(), expected_pro_nanos(81, 1035));

        // The buffered call for equal usage settles the same figure.
        let mut buffered_server = mockito::Server::new_async().await;
        let (inner, responses) =
            pro_adapter_over_a_completed_responses_body(&mut buffered_server).await;
        let buffered = PricingLlmAdapter::new(inner, table_with_the_pro_row())
            .generate(request(PRO_MODEL))
            .await
            .unwrap();
        responses.assert_async().await;
        assert_eq!(buffered.cost.as_ref(), Some(streamed));
    }

    /// Gap 1 on a billed failure, buffered: a `failed` body naming the dated served id with
    /// usage is a `PostSendFailure` whose bill keeps the served id and is priced from the
    /// `gpt-5.5-pro` row, once.
    #[cfg(feature = "openai")]
    #[tokio::test]
    async fn a_billed_failed_body_naming_the_dated_id_is_priced_from_the_undated_row() {
        use serde_json::json;

        let mut server = mockito::Server::new_async().await;
        let mock = responses_json_mock(
            &mut server,
            json!({
                "status": "failed",
                "model": PRO_SERVED,
                "error": {"code": "server_error", "message": "an internal fault"},
                "usage": pro_usage_json()
            }),
        )
        .await;
        let table = table_with_the_pro_row();
        let adapter = PricingLlmAdapter::new(pro_adapter_at(&server.url()), Arc::clone(&table));

        let err = adapter
            .generate(request(PRO_MODEL))
            .await
            .expect_err("a failed body is an error");
        mock.assert_async().await;
        assert!(
            matches!(err, LlmError::PostSendFailure { .. }),
            "expected PostSendFailure, got {err:?}"
        );
        let billed = err
            .billed_usage()
            .expect("the failed body's usage is a bill");
        assert_eq!(billed.model, PRO_SERVED, "the bill keeps the served id");
        assert_eq!(
            billed.cost.as_ref().map(Cost::nanos),
            Some(expected_pro_nanos(81, 1035))
        );

        // Pricing it again leaves the figure unchanged: set once.
        let again = PricingLlmAdapter::price_billed_error(&table, None, err);
        assert_eq!(
            again
                .billed_usage()
                .and_then(|b| b.cost.as_ref())
                .map(Cost::nanos),
            Some(expected_pro_nanos(81, 1035))
        );
    }

    /// Gap 1 on a billed failure, streamed: a `response.failed` event naming the dated served id
    /// with usage ends the stream in an error item whose bill is priced from the row.
    #[cfg(feature = "openai")]
    #[tokio::test]
    async fn a_billed_failed_event_naming_the_dated_id_is_priced_from_the_undated_row() {
        use serde_json::json;

        let mut server = mockito::Server::new_async().await;
        let mock = responses_stream_mock(
            &mut server,
            vec![
                json!({"type": "response.output_text.delta", "output_index": 0, "delta": "Hel"}),
                json!({"type": "response.failed", "response": {
                    "status": "failed",
                    "model": PRO_SERVED,
                    "error": {"code": "server_error", "message": "an internal fault"},
                    "output": [],
                    "usage": pro_usage_json()
                }}),
            ],
        )
        .await;
        let adapter =
            PricingLlmAdapter::new(pro_adapter_at(&server.url()), table_with_the_pro_row());

        let stream = adapter.generate_stream(request(PRO_MODEL)).await.unwrap();
        let items: Vec<_> = Box::into_pin(stream).collect().await;
        mock.assert_async().await;
        let err = items
            .iter()
            .find_map(|item| item.as_ref().err())
            .expect("the stream ends in an error item");
        assert!(
            matches!(err, LlmError::PostSendFailure { .. }),
            "expected PostSendFailure, got {err:?}"
        );
        let billed = err
            .billed_usage()
            .expect("the failed event's usage is a bill");
        assert_eq!(billed.model, PRO_SERVED);
        assert_eq!(
            billed.cost.as_ref().map(Cost::nanos),
            Some(expected_pro_nanos(81, 1035))
        );
    }

    /// A billed `PostSendFailure` from any port that names the dated served id is priced from
    /// the undated row on `generate`, and pricing it again leaves the figure unchanged.
    #[tokio::test]
    async fn a_mock_billed_failure_naming_the_dated_id_is_priced_once() {
        let failure = LlmError::post_send_failure("openai", PRO_MODEL, "response body ended early")
            .with_billed_usage(paladin_ports::output::llm_port::BilledUsage::new(
                PRO_SERVED,
                TokenUsage::new(10, 20),
            ));
        let table = table_with_the_pro_row();
        let adapter = PricingLlmAdapter::new(
            Arc::new(MockLlmAdapter::new().with_error(failure)),
            Arc::clone(&table),
        );

        let err = adapter
            .generate(request(PRO_MODEL))
            .await
            .expect_err("the inner call failed after the send");
        let billed = err.billed_usage().expect("the bill survives the decorator");
        assert_eq!(billed.model, PRO_SERVED);
        let expected = expected_pro_nanos(10, 20);
        assert_eq!(billed.cost.as_ref().map(Cost::nanos), Some(expected));

        let again = PricingLlmAdapter::price_billed_error(&table, None, err);
        assert_eq!(
            again
                .billed_usage()
                .and_then(|b| b.cost.as_ref())
                .map(Cost::nanos),
            Some(expected),
            "priced once"
        );
    }

    /// The price key rule's edge table: only a shape-exact `-YYYY-MM-DD` suffix is removed, only
    /// after an exact miss, only to a row the operator configured.
    #[test]
    fn the_price_key_rule_edge_table() {
        let table = Arc::new(
            PriceTable::new(CurrencyCode::new("USD").unwrap())
                .with_row(
                    PRO_MODEL,
                    PriceRow::new(PRO_PROMPT_RATE, PRO_COMPLETION_RATE).unwrap(),
                )
                .with_row("gpt-4o", PriceRow::new(1, 1).unwrap())
                .with_row("gpt-4.1-2025-04-14", PriceRow::new(2, 2).unwrap()),
        );

        // Priced: the exact id, a dated snapshot of a priced id, and an exact dated row.
        assert_eq!(priced_row_key(&table, PRO_MODEL), Some(PRO_MODEL));
        assert_eq!(priced_row_key(&table, PRO_SERVED), Some(PRO_MODEL));
        assert_eq!(
            priced_row_key(&table, "gpt-4.1-2025-04-14"),
            Some("gpt-4.1-2025-04-14")
        );
        // An exact dated row wins over the undated row.
        let both = Arc::new(
            PriceTable::new(CurrencyCode::new("USD").unwrap())
                .with_row(PRO_MODEL, PriceRow::new(1, 1).unwrap())
                .with_row(PRO_SERVED, PriceRow::new(9, 9).unwrap()),
        );
        assert_eq!(priced_row_key(&both, PRO_SERVED), Some(PRO_SERVED));

        // Unpriced: shape and case must match exactly; nothing is matched by prefix.
        for unpriced in [
            "gpt-4o-mini",
            "gpt-5.5-pro-preview",
            "gpt-5.5-pro-20260423",
            "gpt-5.5-pro-2026-4-23",
            "gpt-5.5-pro-2026-04-2",
            "gpt-5.5-pro-2026-04-233",
            "gpt-5.5-pro-2026_04_23",
            "gpt-5.5-pro-abcd-ef-gh",
            "GPT-5.5-PRO-2026-04-23",
            "gpt-5.5-pro-2026-04-23-extra",
            "-2026-04-23",
            "2026-04-23",
            "",
        ] {
            assert_eq!(priced_row_key(&table, unpriced), None, "{unpriced:?}");
        }
        // A non-ASCII id near the suffix boundary is not a snapshot (and does not panic).
        assert_eq!(undated_snapshot("gpt-é-2026-04-23"), Some("gpt-é"));
        assert_eq!(undated_snapshot("gpt-5.5-pro-2026-04-2é"), None);
        assert_eq!(undated_snapshot("é2026-04-23"), None);
    }
}

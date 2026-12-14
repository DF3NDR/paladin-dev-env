//! One pricing-coverage rule for every place that checks a set of model ids against the price
//! table (MODEL-04, MODEL-05, D-10, D-13).
//!
//! The server's boot check and the assistant create/publish check ask the same
//! question of a list of models: which have no `treasurer.pricing` row, and what follows from
//! that? [`PricingCoverage`] answers both in one place so the two callers cannot drift apart.
//!
//! - "Unpriced" is exactly `PriceTable::row` returning `None` -- the lookup admission and
//!   dispatch use (exact, case-sensitive, no prefix or snapshot matching).
//! - With an allowance configured (`enforce`), anything unpriced is a [`CoverageVerdict::Refuse`].
//! - Without one, anything unpriced is a [`CoverageVerdict::Report`] -- whether or not the price
//!   table has rows (D-13: an empty table makes every model unpriced, and each is still
//!   reported once per process, the rule the settle-time warning follows).
//! - [`PricingCoverage::report`] logs a report through `paladin-llm`'s process-wide warn-once
//!   set, so a model is reported once per process across boot, create/update and settle time.

use std::sync::Arc;

use paladin_core::platform::container::cost::PriceTable;
use paladin_llm::pricing::{PRICING_LOG_TARGET, claim_unpriced_model_warning};

/// What a [`PricingCoverage`] check says should happen to a list of models.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum CoverageVerdict {
    /// Every model has a price row (or the list is empty): nothing to do.
    Clear,
    /// No allowance is enforced: the sorted, de-duplicated unpriced models are reported, and
    /// nothing is refused.
    Report(Vec<String>),
    /// An allowance is enforced: the sorted, de-duplicated unpriced models make the caller
    /// refuse.
    Refuse(Vec<String>),
}

/// The pricing-coverage rule: a price table plus whether an allowance is enforced.
#[derive(Debug, Clone)]
pub(crate) struct PricingCoverage {
    prices: Arc<PriceTable>,
    enforce: bool,
}

impl PricingCoverage {
    /// A coverage rule over `prices`; `enforce` is `true` when a Treasurer with an allowance is
    /// configured (unpriced models are then refused rather than reported).
    // Built only by the server wiring (`run_api_wiring`, behind `web-server`) and tests; every
    // other method here is also reached from the assistant service in every feature set.
    #[cfg_attr(not(feature = "web-server"), allow(dead_code))]
    pub(crate) fn new(prices: Arc<PriceTable>, enforce: bool) -> Self {
        Self { prices, enforce }
    }

    /// The models among `models` with no price row, sorted and de-duplicated. Exact and
    /// case-sensitive, like admission's own lookup.
    pub(crate) fn unpriced<'a>(&self, models: impl IntoIterator<Item = &'a str>) -> Vec<String> {
        models
            .into_iter()
            .filter(|model| self.prices.row(model).is_none())
            .map(str::to_owned)
            .collect::<std::collections::BTreeSet<String>>()
            .into_iter()
            .collect()
    }

    /// The verdict for `models`: refuse when enforcing and anything is unpriced, report when not
    /// enforcing and anything is unpriced (an empty price table included, D-13), else clear.
    pub(crate) fn verdict<'a>(&self, models: impl IntoIterator<Item = &'a str>) -> CoverageVerdict {
        let unpriced = self.unpriced(models);
        if unpriced.is_empty() {
            CoverageVerdict::Clear
        } else if self.enforce {
            CoverageVerdict::Refuse(unpriced)
        } else {
            CoverageVerdict::Report(unpriced)
        }
    }

    /// Report every unpriced model among `models` once per process (D-13), naming `context`
    /// (for example `assistant demo` or `graph demo`), and return the models newly claimed.
    ///
    /// Each unpriced model is claimed through [`claim_unpriced_model_warning`] before its line
    /// is logged under `paladin::pricing`, so a model already reported (at boot, by an earlier
    /// create, or at settle time) is not reported again. Nothing is refused whatever the
    /// enforcement setting: a caller that enforces matches on [`Self::verdict`] instead. The
    /// context and model are escaped with `escape_debug`, since both can be caller-supplied
    /// text and a newline must not forge a second log line (T-67-16).
    pub(crate) fn report<'a>(
        &self,
        context: &str,
        models: impl IntoIterator<Item = &'a str>,
    ) -> Vec<String> {
        let mut claimed = Vec::new();
        for model in self.unpriced(models) {
            if !claim_unpriced_model_warning(&model) {
                continue;
            }
            log::warn!(
                target: PRICING_LOG_TARGET,
                "model `{}` named by {} has no treasurer.pricing row; nothing is refused \
                 because no allowance is configured -- add a treasurer.pricing row for it \
                 before configuring an allowance, or runs on it will be refused at admission \
                 (422 model_unpriced) for a principal with a ceiling",
                model.escape_debug(),
                context.escape_debug()
            );
            claimed.push(model);
        }
        claimed
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use paladin_core::platform::container::cost::{CurrencyCode, PriceRow};

    fn table(models: &[&str]) -> Arc<PriceTable> {
        let mut table = PriceTable::new(CurrencyCode::new("USD").expect("usd"));
        for model in models {
            table = table.with_row(*model, PriceRow::new(1, 1).expect("a row"));
        }
        Arc::new(table)
    }

    /// (enforce) x (empty table / rows) x (all priced / some unpriced), D-10 and D-13.
    #[test]
    fn verdict_table() {
        let unpriced = vec!["gpt-4o-mini", "claude-x"];
        let priced = vec!["gpt-4o-mini"];
        let cases: [(bool, Arc<PriceTable>, &Vec<&str>, CoverageVerdict); 9] = [
            // Enforcing: anything unpriced refuses, sorted.
            (
                true,
                table(&["gpt-4o-mini"]),
                &unpriced,
                CoverageVerdict::Refuse(vec!["claude-x".into()]),
            ),
            (
                true,
                table(&[]),
                &unpriced,
                CoverageVerdict::Refuse(vec!["claude-x".into(), "gpt-4o-mini".into()]),
            ),
            (
                true,
                table(&["gpt-4o-mini"]),
                &priced,
                CoverageVerdict::Clear,
            ),
            // Not enforcing: reported, with an empty table as with a populated one (D-13).
            (
                false,
                table(&["gpt-4o-mini"]),
                &unpriced,
                CoverageVerdict::Report(vec!["claude-x".into()]),
            ),
            (
                false,
                table(&[]),
                &unpriced,
                CoverageVerdict::Report(vec!["claude-x".into(), "gpt-4o-mini".into()]),
            ),
            (
                false,
                table(&[]),
                &priced,
                CoverageVerdict::Report(vec!["gpt-4o-mini".into()]),
            ),
            // Nothing unpriced is clear whatever the setting.
            (
                false,
                table(&["gpt-4o-mini"]),
                &priced,
                CoverageVerdict::Clear,
            ),
            (true, table(&[]), &vec![], CoverageVerdict::Clear),
            (false, table(&[]), &vec![], CoverageVerdict::Clear),
        ];
        for (enforce, prices, models, expected) in cases {
            let coverage = PricingCoverage::new(prices, enforce);
            assert_eq!(
                coverage.verdict(models.iter().copied()),
                expected,
                "enforce={enforce} models={models:?}"
            );
        }
    }

    #[test]
    fn unpriced_is_sorted_deduplicated_exact_and_case_sensitive() {
        let coverage = PricingCoverage::new(table(&["gpt-4o-mini"]), true);
        assert_eq!(
            coverage.unpriced(["zeta", "GPT-4O-MINI", "alpha", "zeta", "gpt-4o-mini"]),
            vec!["GPT-4O-MINI", "alpha", "zeta"]
        );
        // A dated snapshot is not matched to its undated row here (admission's own lookup).
        assert_eq!(
            coverage.unpriced(["gpt-4o-mini-2024-07-18"]),
            vec!["gpt-4o-mini-2024-07-18"]
        );
    }

    /// `report` claims through the shared set: each model once per process. Uses ids no other
    /// test in this binary claims (D-22).
    #[test]
    fn report_claims_each_unpriced_model_once() {
        let coverage = PricingCoverage::new(table(&[]), false);
        let first = coverage.report(
            "assistant demo",
            [
                "coverage-report-a",
                "coverage-report-b",
                "coverage-report-a",
            ],
        );
        assert_eq!(first, vec!["coverage-report-a", "coverage-report-b"]);
        let second = coverage.report(
            "assistant other",
            ["coverage-report-a", "coverage-report-c"],
        );
        assert_eq!(second, vec!["coverage-report-c"], "a is already claimed");
        // A priced model is never claimed.
        let priced = PricingCoverage::new(table(&["coverage-report-d"]), false);
        assert!(priced.report("x", ["coverage-report-d"]).is_empty());
        assert!(claim_unpriced_model_warning("coverage-report-d"));
    }
}

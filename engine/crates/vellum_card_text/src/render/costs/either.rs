//! A choice of costs: what every way to pay has in common, and one after a keyword.

use super::super::Ctx;
use super::super::words::list;
use crate::cost::{Cost, CostPart};

impl Ctx {
    /// "{3}, {T} or {U}, {T}": what every alternative shares is written with each. Nothing where
    /// the cost is no such choice.
    pub(super) fn either_beside_shared(&mut self, cost: &Cost) -> Option<String> {
        let [CostPart::OneOf(alternatives), shared @ ..] = cost.parts() else {
            return None;
        };
        if shared.is_empty()
            || !cost.mana.is_zero()
            || !alternatives.iter().all(|cost| cost.parts().is_empty())
        {
            return None;
        }
        let each: Vec<String> = (alternatives.iter())
            .map(|cost| self.cost_text(&Cost::of(cost.mana, shared)))
            .collect();
        Some(list(&each, "or"))
    }

    /// The cost after a keyword's dash, "Pay eight {E}". A choice of payments says "Pay" once:
    /// "Pay {2} or {E}{E}{E}".
    pub(in crate::render) fn keyword_cost(&mut self, cost: &Cost) -> String {
        if let [CostPart::OneOf(alternatives)] = cost.parts()
            && cost.mana.is_zero()
        {
            let each: Vec<String> = alternatives.iter().map(|c| super::paid(*c)).collect();
            return format!("Pay {}", list(&each, "or"));
        }
        self.cost_text(cost)
    }
}

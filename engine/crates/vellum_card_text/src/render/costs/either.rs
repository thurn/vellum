//! A choice of mana costs beside what every way to pay has in common.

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
}

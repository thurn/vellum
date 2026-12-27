//! What the check asks of a cost to attack that is not mana ([`crate::Governed::AttackCostPart`]).

use super::{Checked, Malformed, Scope};
use crate::cost::CostPart;

impl Scope<'_> {
    /// Whether the engine can take `cost` as attackers are declared
    /// ([`CostPart::paid_to_attack`]).
    pub(super) const fn cost_to_attack(self, cost: &CostPart) -> Checked {
        match cost.paid_to_attack() {
            Some((_, chosen)) => self.filter(&chosen.filter),
            None => Err(Malformed::NotYet(
                "a cost to attack other than returning or sacrificing permanents",
            )),
        }
    }
}

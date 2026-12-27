//! Whether recover ([`Ability::recover`]) has a cost that its effect can ask for as it resolves.

use super::costs::no_mana;
use super::{Checked, snow};
use crate::cost::CostPart;
use crate::effect::{Amount, Players};
use crate::{Ability, Malformed};

/// Whether `ability` is recover with mana alone and no {X}, or with "half your life, rounded up"
/// alone ([`Malformed::MayPayCost`]).
pub(super) const fn cost(ability: &Ability) -> Checked {
    let cost = ability.cost();
    if let Err(malformed) = snow::as_it_resolves(cost) {
        return Err(malformed);
    }
    let payable = match cost.parts() {
        [] => !no_mana(cost) && cost.mana.x == 0,
        [
            CostPart::LifeFor(Amount::Half {
                of: Amount::Life(Players::You),
                round_up: true,
            }),
        ] => no_mana(cost),
        _ => false,
    };
    if ability.is_recover() && payable {
        Ok(())
    } else {
        Err(Malformed::MayPayCost)
    }
}

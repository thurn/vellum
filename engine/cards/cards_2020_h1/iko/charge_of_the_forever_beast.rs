// Generated from the card store by `just card header`: notes go below the end marker.
//! Charge of the Forever-Beast {2}{G}
//! Sorcery
//!
//! As an additional cost to cast this spell, reveal a creature card from your hand.
//! Charge of the Forever-Beast deals damage to target creature or planeswalker equal to the
//! revealed card's power.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const CREATURE_IN_HAND: Objects = Objects::All {
    zone: Zone::Hand,
    filter: Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
};

pub static CARD: CardDef = Printed::ChargeOfTheForeverBeast
    .additional_cost(&[CostPart::choose(&CREATURE_IN_HAND)])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(Filter::Types(
            Types::CREATURE.union(Types::PLANESWALKER),
        )))
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Power(Objects::Paid(CostAction::Choose)),
        })])
    .card();

// Generated from the card store by `just card header`: notes go below the end marker.
//! Devour in Flames {2}{R}
//! Sorcery
//!
//! As an additional cost to cast this spell, return a land you control to its owner's hand.
//! Devour in Flames deals 5 damage to target creature or planeswalker.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DevourInFlames
    .additional_cost(&[CostPart::return_to_hand(Filter::Types(Types::LAND))])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::PLANESWALKER),
            ]),
        ))
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Fixed(5),
        })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}

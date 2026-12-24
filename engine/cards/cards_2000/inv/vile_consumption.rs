// Generated from the card store by `just card header`: notes go below the end marker.
//! Vile Consumption {1}{U}{B}
//! Enchantment
//!
//! All creatures have "At the beginning of your upkeep, sacrifice this creature unless you pay 1
//! life."
// End of the generated card header.
// Provisional (unread 333712e72021, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VileConsumption
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::Types(Types::CREATURE)),
        condition: None,
        modifications: &[Modification::grant(0)],
    })])
    .grants(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&unless(
            &sacrifice(this()),
            you(),
            Cost::of_parts(&[CostPart::Life(1)]),
        )),
    ])
    .card();

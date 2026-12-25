// Generated from the card store by `just card header`: notes go below the end marker.
//! Cirith Ungol Patrol {4}{B}
//! Creature — Orc Soldier, 4/5
//!
//! {1}, {T}, Sacrifice another creature: Draw a card, then create a Food token. (It's an artifact
//! with "{2}, {T}, Sacrifice this token: You gain 3 life.")
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::FOOD;

pub static CARD: CardDef = Printed::CirithUngolPatrol
    .abilities(&[Ability::activated(Cost::of(
        mana("{1}"),
        &[
            CostPart::TAP,
            CostPart::sacrifice_another(Filter::Types(Types::CREATURE)),
        ],
    ))
    .effect(&sequence(&[draw(you(), 1), create_tokens(you(), &FOOD, 1)]))])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card()
    .creating(&[&FOOD]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}

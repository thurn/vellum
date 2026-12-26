// Generated from the card store by `just card header`: notes go below the end marker.
//! Unnatural Growth {1}{G}{G}{G}{G}
//! Enchantment
//!
//! At the beginning of each combat, double the power and toughness of each creature you control
//! until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
pub static CARD: CardDef = Printed::UnnaturalGrowth
    .abilities(&[Ability::triggered(&Trigger::step(
        TurnStep::BeginningOfCombat,
        Players::EachPlayer,
    ))
    .effect(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        &[Modification::MultiplyPt {
            factor: 2,
            power: true,
            toughness: true,
        }],
        Duration::EndOfTurn,
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}

// Generated from the card store by `just card header`: notes go below the end marker.
//! Protean Raider {1}{U}{R}
//! Creature — Shapeshifter Pirate, 2/2
//!
//! Raid — If you attacked this turn, you may have this creature enter as a copy of any creature on
//! the battlefield.
// End of the generated card header.
// Provisional (proof, no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ProteanRaider
    .abilities(&[Ability::replacing(&Replacement::enter_as_copy(
        &Filter::Types(Types::CREATURE),
        None,
    ))
    .only_if(&Condition::Compare(
        Amount::Tally(Players::You, Tally::AttackersDeclared, Span::ThisTurn),
        Comparison::AtLeast,
        Amount::Fixed(1),
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}

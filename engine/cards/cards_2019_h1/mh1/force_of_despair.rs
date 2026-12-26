// Generated from the card store by `just card header`: notes go below the end marker.
//! Force of Despair {1}{B}{B}
//! Instant
//!
//! If it's not your turn, you may exile a black card from your hand rather than pay this spell's
//! mana cost.
//! Destroy all creatures that entered this turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ForceOfDespair
    .abilities(&[Ability::spell().effect(&destroy(permanents(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::EnteredThisTurn,
    ]))))])
    .casting(&[CastingOption::alternative_if(
        &Condition::Not(&Condition::TurnOf(Players::You)),
        ManaCost::NONE,
        &[CostPart::exile(
            1,
            Zone::Hand,
            Filter::Colors(Colors::BLACK),
        )],
    )])
    .card();

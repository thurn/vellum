// Generated from the card store by `just card header`: notes go below the end marker.
//! Heat Stroke {2}{R}
//! Enchantment
//!
//! At end of combat, destroy each creature that blocked or was blocked this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HeatStroke
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::EndOfCombat, Players::EachPlayer)).effect(
            &destroy(permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::BlockedOrBlockedByMatchingThisTurn(&Filter::Types(Types::CREATURE)),
            ]))),
        ),
    ])
    .card();

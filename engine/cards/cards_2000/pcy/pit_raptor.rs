// Generated from the card store by `just card header`: notes go below the end marker.
//! Pit Raptor {2}{B}{B}
//! Creature — Bird Mercenary, 4/3
//!
//! Flying, first strike
//! At the beginning of your upkeep, sacrifice this creature unless you pay {2}{B}{B}.
// End of the generated card header.
// Provisional (unread 7710b2f71433, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef =
    Printed::PitRaptor
        .keywords(Keywords::FIRST_STRIKE.union(Keywords::FLYING))
        .abilities(&[
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
                .effect(&unless_pays(&sacrifice(this()), you(), mana("{2}{B}{B}"))),
        ])
        .card();

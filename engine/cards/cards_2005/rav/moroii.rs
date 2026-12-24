// Generated from the card store by `just card header`: notes go below the end marker.
//! Moroii {2}{U}{B}
//! Creature — Vampire, 4/4
//!
//! Flying
//! At the beginning of your upkeep, you lose 1 life.
// End of the generated card header.
// Provisional (unread 274ce1e0a972, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Moroii
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&lose_life(you(), 1)),
    ])
    .card();

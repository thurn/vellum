// Generated from the card store by `just card header`: notes go below the end marker.
//! Phantasmal Forces {3}{U}
//! Creature — Illusion, 4/1
//!
//! Flying
//! At the beginning of your upkeep, sacrifice this creature unless you pay {U}.
// End of the generated card header.
// Provisional (unread 8eae30e13361, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef =
    Printed::PhantasmalForces
        .keywords(Keywords::FLYING)
        .abilities(&[
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
                .effect(&unless_pays(&sacrifice(this()), you(), mana("{U}"))),
        ])
        .card();

// Generated from the card store by `just card header`: notes go below the end marker.
//! Junún Efreet {1}{B}{B}
//! Creature — Efreet, 3/3
//!
//! Flying
//! At the beginning of your upkeep, sacrifice this creature unless you pay {B}{B}.
// End of the generated card header.
// Provisional (unread c54c5b23017f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef =
    Printed::JununEfreet
        .keywords(Keywords::FLYING)
        .abilities(&[
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
                .effect(&unless_pays(&sacrifice(this()), you(), mana("{B}{B}"))),
        ])
        .card();

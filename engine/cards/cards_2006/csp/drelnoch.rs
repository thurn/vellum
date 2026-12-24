// Generated from the card store by `just card header`: notes go below the end marker.
//! Drelnoch {4}{U}
//! Creature — Yeti Mutant, 3/3
//!
//! Whenever this creature becomes blocked, you may draw two cards.
// End of the generated card header.
// Provisional (unread 76b27ec84617, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Drelnoch
    .abilities(
        &[Ability::triggered(&Trigger::BECOMES_BLOCKED).effect(&may(you(), &draw(you(), 2)))],
    )
    .card();

// Generated from the card store by `just card header`: notes go below the end marker.
//! Saprazzan Heir {1}{U}
//! Creature — Merfolk, 1/1
//!
//! Whenever this creature becomes blocked, you may draw three cards.
// End of the generated card header.
// Provisional (unread a40a70e40491, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SaprazzanHeir
    .abilities(
        &[Ability::triggered(&Trigger::BECOMES_BLOCKED).effect(&may(you(), &draw(you(), 3)))],
    )
    .card();

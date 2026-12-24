// Generated from the card store by `just card header`: notes go below the end marker.
//! Chambered Nautilus {2}{U}
//! Creature — Nautilus Beast, 2/2
//!
//! Whenever this creature becomes blocked, you may draw a card.
// End of the generated card header.
// Provisional (unread d580eb623000, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChamberedNautilus
    .abilities(
        &[Ability::triggered(&Trigger::BECOMES_BLOCKED).effect(&may(you(), &draw(you(), 1)))],
    )
    .card();

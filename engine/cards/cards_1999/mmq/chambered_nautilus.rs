// Generated from the card store by `just card header`: notes go below the end marker.
//! Chambered Nautilus {2}{U}
//! Creature — Nautilus Beast, 2/2
//!
//! Whenever this creature becomes blocked, you may draw a card.
// End of the generated card header.
// Phase draft d580eb623000: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChamberedNautilus
    .abilities(
        &[Ability::triggered(&Trigger::BECOMES_BLOCKED).effect(&may(you(), &draw(you(), 1)))],
    )
    .card();

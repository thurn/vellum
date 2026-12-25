// Generated from the card store by `just card header`: notes go below the end marker.
//! Vedalken Ghoul {U}{B}
//! Creature — Vedalken Zombie, 1/1
//!
//! Whenever this creature becomes blocked, defending player loses 4 life.
// End of the generated card header.
// Provisional (unread aff4ce44003d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VedalkenGhoul
    .abilities(&[
        Ability::triggered(&Trigger::BECOMES_BLOCKED).effect(&lose_life(defending_player(), 4))
    ])
    .card();

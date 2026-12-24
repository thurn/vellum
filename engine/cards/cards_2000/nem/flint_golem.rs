// Generated from the card store by `just card header`: notes go below the end marker.
//! Flint Golem {4}
//! Artifact Creature — Golem, 2/3
//!
//! Whenever this creature becomes blocked, defending player mills three cards.
// End of the generated card header.
// Provisional (unread df0fe26427fe, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FlintGolem
    .abilities(
        &[Ability::triggered(&Trigger::BECOMES_BLOCKED).effect(&mill(defending_player(), 3))],
    )
    .card();

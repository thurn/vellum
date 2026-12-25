// Generated from the card store by `just card header`: notes go below the end marker.
//! Silent Skimmer {3}{B}
//! Creature — Eldrazi Drone, 0/4
//!
//! Devoid (This card has no color.)
//! Flying
//! Whenever this creature attacks, defending player loses 2 life.
// End of the generated card header.
// Provisional (unread d3109ef70e99, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SilentSkimmer
    .keywords(Keywords::DEVOID.union(Keywords::FLYING))
    .abilities(&[whenever_attacks(&lose_life(defending_player(), 2))])
    .card();

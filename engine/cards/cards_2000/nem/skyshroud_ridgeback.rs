// Generated from the card store by `just card header`: notes go below the end marker.
//! Skyshroud Ridgeback {G}
//! Creature — Beast, 2/3
//!
//! Fading 2 (This creature enters with two fade counters on it. At the beginning of your upkeep,
//! remove a fade counter from it. If you can't, sacrifice it.)
// End of the generated card header.
// Provisional (unread 3dd5b2301730, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkyshroudRidgeback
    .abilities(&[Ability::fading(2), Ability::fading_upkeep()])
    .card();

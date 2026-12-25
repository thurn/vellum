// Generated from the card store by `just card header`: notes go below the end marker.
//! Cloudskate {1}{U}
//! Creature — Illusion, 2/2
//!
//! Flying
//! Fading 3 (This creature enters with three fade counters on it. At the beginning of your upkeep,
//! remove a fade counter from it. If you can't, sacrifice it.)
// End of the generated card header.
// Provisional (unread 7174825c34ff, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Cloudskate
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::fading(3), Ability::fading_upkeep()])
    .card();

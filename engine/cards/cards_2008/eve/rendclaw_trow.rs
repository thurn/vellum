// Generated from the card store by `just card header`: notes go below the end marker.
//! Rendclaw Trow {2}{B/G}
//! Creature — Troll, 2/2
//!
//! Wither (This deals damage to creatures in the form of -1/-1 counters.)
//! Persist (When this creature dies, if it had no -1/-1 counters on it, return it to the
//! battlefield under its owner's control with a -1/-1 counter on it.)
// End of the generated card header.
// Provisional (unread 3385409f79f0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RendclawTrow
    .keywords(Keywords::WITHER)
    .abilities(&[Ability::persist()])
    .card();

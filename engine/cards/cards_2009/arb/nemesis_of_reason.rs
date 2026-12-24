// Generated from the card store by `just card header`: notes go below the end marker.
//! Nemesis of Reason {3}{U}{B}
//! Creature — Leviathan Horror, 3/7
//!
//! Whenever this creature attacks, defending player mills ten cards.
// End of the generated card header.
// Provisional (unread a10acc1fea62, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NemesisOfReason
    .abilities(&[whenever_attacks(&mill(defending_player(), 10))])
    .card();

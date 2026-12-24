// Generated from the card store by `just card header`: notes go below the end marker.
//! Ringwarden Owl {3}{U}{U}
//! Creature — Bird, 3/3
//!
//! Flying (This creature can't be blocked except by creatures with flying or reach.)
//! Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
// End of the generated card header.
// Provisional (unread 2228c89ce947, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RingwardenOwl
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::prowess()])
    .card();

// Generated from the card store by `just card header`: notes go below the end marker.
//! Fortress Kin-Guard {1}{W}
//! Creature — Dog Soldier, 1/2
//!
//! When this creature enters, it endures 1. (Put a +1/+1 counter on it or create a 1/1 white Spirit
//! creature token.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{ENDURING_SPIRIT, endure};

pub static CARD: CardDef = Printed::FortressKinGuard
    .abilities(&[when_enters(&Effect::Keyword(&endure(
        this(),
        Amount::Fixed(1),
    )))])
    .card()
    .creating(&[&ENDURING_SPIRIT]);

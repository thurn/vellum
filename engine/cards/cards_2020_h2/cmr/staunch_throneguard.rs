// Generated from the card store by `just card header`: notes go below the end marker.
//! Staunch Throneguard {5}
//! Artifact Creature — Construct, 2/5
//!
//! Vigilance
//! When this creature enters, you become the monarch.
// End of the generated card header.
// Provisional (unread e7d0150282bc, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StaunchThroneguard
    .keywords(Keywords::VIGILANCE)
    .abilities(&[when_enters(&become_monarch(you()))])
    .card()
    .creating(&[&crate::designations::THE_MONARCH]);

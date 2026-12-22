// Generated from the card store by `just card header`: notes go below the end marker.
//! Goldmeadow Dodger {W}
//! Creature — Kithkin Rogue, 1/1
//!
//! This creature can't be blocked by creatures with power 4 or greater.
// End of the generated card header.
// Phase draft cbc056e3b097: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoldmeadowDodger
    .abilities(&[Ability::rule_change(&blocked_by(
        Objects::This,
        BlockedBy::Matching(&power_at_least(4)),
    ))])
    .card();

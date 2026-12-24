// Generated from the card store by `just card header`: notes go below the end marker.
//! Goldmeadow Dodger {W}
//! Creature — Kithkin Rogue, 1/1
//!
//! This creature can't be blocked by creatures with power 4 or greater.
// End of the generated card header.
// Provisional (unread cbc056e3b097, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoldmeadowDodger
    .abilities(&[Ability::rule_change(&blocked_by(
        Objects::This,
        BlockedBy::Matching(&power_at_least(4)),
    ))])
    .card();

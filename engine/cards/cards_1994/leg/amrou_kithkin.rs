// Generated from the card store by `just card header`: notes go below the end marker.
//! Amrou Kithkin {W}{W}
//! Creature — Kithkin, 1/1
//!
//! This creature can't be blocked by creatures with power 3 or greater.
// End of the generated card header.
// Provisional (unread bd37835f0d12, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AmrouKithkin
    .abilities(&[Ability::rule_change(&blocked_by(
        Objects::This,
        BlockedBy::Matching(&power_at_least(3)),
    ))])
    .card();

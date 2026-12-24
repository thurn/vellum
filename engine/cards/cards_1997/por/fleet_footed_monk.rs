// Generated from the card store by `just card header`: notes go below the end marker.
//! Fleet-Footed Monk {1}{W}
//! Creature — Human Monk, 1/1
//!
//! This creature can't be blocked by creatures with power 2 or greater.
// End of the generated card header.
// Provisional (unread e7780cc52d7a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FleetFootedMonk
    .abilities(&[Ability::rule_change(&blocked_by(
        Objects::This,
        BlockedBy::Matching(&power_at_least(2)),
    ))])
    .card();

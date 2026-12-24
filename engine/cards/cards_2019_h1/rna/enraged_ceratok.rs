// Generated from the card store by `just card header`: notes go below the end marker.
//! Enraged Ceratok {2}{G}{G}
//! Creature — Rhino, 4/4
//!
//! This creature can't be blocked by creatures with power 2 or less.
// End of the generated card header.
// Provisional (unread 1d05eef22e2a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EnragedCeratok
    .abilities(&[Ability::rule_change(&blocked_by(
        Objects::This,
        BlockedBy::Matching(&power_at_most(2)),
    ))])
    .card();

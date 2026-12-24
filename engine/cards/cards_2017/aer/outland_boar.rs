// Generated from the card store by `just card header`: notes go below the end marker.
//! Outland Boar {2}{R}{G}
//! Creature — Boar, 4/4
//!
//! This creature can't be blocked by creatures with power 2 or less.
// End of the generated card header.
// Provisional (unread 22d72be45136, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OutlandBoar
    .abilities(&[Ability::rule_change(&blocked_by(
        Objects::This,
        BlockedBy::Matching(&power_at_most(2)),
    ))])
    .card();

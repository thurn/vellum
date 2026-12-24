// Generated from the card store by `just card header`: notes go below the end marker.
//! Bog Rats {B}
//! Creature — Rat, 1/1
//!
//! This creature can't be blocked by Walls.
// End of the generated card header.
// Provisional (unread 416f3a72fc30, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BogRats
    .abilities(&[Ability::rule_change(&blocked_by(
        Objects::This,
        BlockedBy::Matching(&Filter::Subtype(Subtype::Wall)),
    ))])
    .card();

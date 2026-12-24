// Generated from the card store by `just card header`: notes go below the end marker.
//! Giltgrove Stalker {1}{G}
//! Creature — Merfolk Warrior, 2/1
//!
//! This creature can't be blocked by creatures with power 2 or less.
// End of the generated card header.
// Provisional (unread 035a7238ebc0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GiltgroveStalker
    .abilities(&[Ability::rule_change(&blocked_by(
        Objects::This,
        BlockedBy::Matching(&power_at_most(2)),
    ))])
    .card();

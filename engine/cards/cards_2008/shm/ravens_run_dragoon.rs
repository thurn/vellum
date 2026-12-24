// Generated from the card store by `just card header`: notes go below the end marker.
//! Raven's Run Dragoon {2}{G/W}{G/W}
//! Creature — Elf Knight, 3/3
//!
//! This creature can't be blocked by black creatures.
// End of the generated card header.
// Provisional (unread 44c4ed26c5a3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RavensRunDragoon
    .abilities(&[Ability::rule_change(&blocked_by(
        Objects::This,
        BlockedBy::Matching(&Filter::Colors(Colors::BLACK)),
    ))])
    .card();

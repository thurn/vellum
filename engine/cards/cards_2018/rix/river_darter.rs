// Generated from the card store by `just card header`: notes go below the end marker.
//! River Darter {2}{U}
//! Creature — Merfolk Warrior, 2/3
//!
//! This creature can't be blocked by Dinosaurs.
// End of the generated card header.
// Provisional (unread 9b538e86c9a0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RiverDarter
    .abilities(&[Ability::rule_change(&blocked_by(
        Objects::This,
        BlockedBy::Matching(&Filter::Subtype(Subtype::Dinosaur)),
    ))])
    .card();

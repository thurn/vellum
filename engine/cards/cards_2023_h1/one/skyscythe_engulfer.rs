// Generated from the card store by `just card header`: notes go below the end marker.
//! Skyscythe Engulfer {5}{G}
//! Creature — Phyrexian Beast, 6/5
//!
//! Reach, trample
//! This creature can't be blocked by creatures with flying.
// End of the generated card header.
// Provisional (unread e3f2f670bc87, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkyscytheEngulfer
    .keywords(Keywords::REACH.union(Keywords::TRAMPLE))
    .abilities(&[Ability::rule_change(&blocked_by(
        Objects::This,
        BlockedBy::Matching(&Filter::Keywords(Keywords::FLYING)),
    ))])
    .card();

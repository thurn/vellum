// Generated from the card store by `just card header`: notes go below the end marker.
//! Skyscythe Engulfer {5}{G}
//! Creature — Phyrexian Beast, 6/5
//!
//! Reach, trample
//! This creature can't be blocked by creatures with flying.
// End of the generated card header.
// Phase draft e3f2f670bc87: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkyscytheEngulfer
    .keywords(Keywords::REACH.union(Keywords::TRAMPLE))
    .abilities(&[Ability::rule_change(&blocked_by(
        Objects::This,
        BlockedBy::Matching(&Filter::Keywords(Keywords::FLYING)),
    ))])
    .card();

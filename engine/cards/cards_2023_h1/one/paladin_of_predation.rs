// Generated from the card store by `just card header`: notes go below the end marker.
//! Paladin of Predation {5}{G}{G}
//! Creature — Phyrexian Knight, 6/7
//!
//! Toxic 6 (Players dealt combat damage by this creature also get six poison counters.)
//! This creature can't be blocked by creatures with power 2 or less.
// End of the generated card header.
// Phase draft 57d622a604ab: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PaladinOfPredation
    .abilities(&[
        Ability::toxic(6),
        Ability::rule_change(&blocked_by(
            Objects::This,
            BlockedBy::Matching(&power_at_most(2)),
        )),
    ])
    .card();

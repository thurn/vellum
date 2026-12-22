// Generated from the card store by `just card header`: notes go below the end marker.
//! Vine Mare {2}{G}{G}
//! Creature — Elemental Horse, 5/3
//!
//! Hexproof (This creature can't be the target of spells or abilities your opponents control.)
//! This creature can't be blocked by black creatures.
// End of the generated card header.
// Phase draft af8c9b6341f0: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VineMare
    .keywords(Keywords::HEXPROOF)
    .abilities(&[Ability::rule_change(&blocked_by(
        Objects::This,
        BlockedBy::Matching(&Filter::Colors(Colors::BLACK)),
    ))])
    .card();

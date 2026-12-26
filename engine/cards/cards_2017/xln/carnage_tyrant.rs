// Generated from the card store by `just card header`: notes go below the end marker.
//! Carnage Tyrant {4}{G}{G}
//! Creature — Dinosaur, 7/6
//!
//! This spell can't be countered.
//! Trample, hexproof
// End of the generated card header.
// Provisional (unread 0d78ece1a2b3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CarnageTyrant
    .keywords(Keywords::HEXPROOF.union(Keywords::TRAMPLE))
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::EachPlayer,
        what: Governed::Counter(Objects::This),
        when: When::Never,
    })])
    .card();

// Generated from the card store by `just card header`: notes go below the end marker.
//! Giant Cindermaw {2}{R}
//! Creature — Dinosaur Beast, 4/3
//!
//! Trample (This creature can deal excess combat damage to the player or planeswalker it's
//! attacking.)
//! Players can't gain life.
// End of the generated card header.
// Phase draft 9f437a533c6a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GiantCindermaw
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::EachPlayer,
        what: Governed::Player(PlayerRules::CANT_GAIN_LIFE),
        when: When::AsUsual,
    })])
    .card();

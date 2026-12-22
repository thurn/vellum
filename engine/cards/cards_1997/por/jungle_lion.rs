// Generated from the card store by `just card header`: notes go below the end marker.
//! Jungle Lion {G}
//! Creature — Cat, 2/1
//!
//! This creature can't block.
// End of the generated card header.
// Phase draft b28f8a2148b3: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JungleLion
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::Block(Objects::This),
        when: When::Never,
    })])
    .card();

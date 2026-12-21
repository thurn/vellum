// Generated from the card store by `just card header`: notes go below the end marker.
//! Craven Giant {2}{R}
//! Creature — Giant, 4/1
//!
//! This creature can't block.
// End of the generated card header.
// Phase draft 0c25a76f2eb5: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CravenGiant
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::Block(Objects::This),
        when: When::Never,
    })])
    .card();

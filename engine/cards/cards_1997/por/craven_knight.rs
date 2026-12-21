// Generated from the card store by `just card header`: notes go below the end marker.
//! Craven Knight {1}{B}
//! Creature — Human Knight, 2/2
//!
//! This creature can't block.
// End of the generated card header.
// Phase draft af565d45879f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CravenKnight
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::Block(Objects::This),
        when: When::Never,
    })])
    .card();

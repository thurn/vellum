// Generated from the card store by `just card header`: notes go below the end marker.
//! Young Wei Recruits {1}{B}
//! Creature — Human Soldier, 2/2
//!
//! This creature can't block.
// End of the generated card header.
// Phase draft af442d2b10f3: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::YoungWeiRecruits
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::Block(Objects::This),
        when: When::Never,
    })])
    .card();

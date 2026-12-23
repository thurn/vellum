// Generated from the card store by `just card header`: notes go below the end marker.
//! Vigean Hydropon {1}{G}{U}
//! Creature — Plant Mutant, 0/0
//!
//! Graft 5 (This creature enters with five +1/+1 counters on it. Whenever another creature enters,
//! you may move a +1/+1 counter from this creature onto it.)
//! This creature can't attack or block.
// End of the generated card header.
// Phase draft d55b827799df: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VigeanHydropon
    .abilities(&[
        Ability::graft(5),
        Ability::graft_move(),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::AttackOrBlock(Objects::This),
            when: When::Never,
        }),
    ])
    .card();

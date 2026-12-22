// Generated from the card store by `just card header`: notes go below the end marker.
//! Prowling Serpopard {1}{G}{G}
//! Creature — Cat Snake, 4/3
//!
//! This spell can't be countered.
//! Creature spells you control can't be countered.
// End of the generated card header.
// Phase draft eb08d7d5eb59: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ProwlingSerpopard
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::Counter(Objects::This),
            when: When::Never,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Counter(Objects::All {
                zone: Zone::Stack,
                filter: Filter::Types(Types::CREATURE),
            }),
            when: When::Never,
        }),
    ])
    .card();

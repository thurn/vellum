// Generated from the card store by `just card header`: notes go below the end marker.
//! Prowling Serpopard {1}{G}{G}
//! Creature — Cat Snake, 4/3
//!
//! This spell can't be countered.
//! Creature spells you control can't be countered.
// End of the generated card header.
// Provisional (unread eb08d7d5eb59, rulings, ui): `just set debt` says what is left to settle.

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

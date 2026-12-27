// Generated from the card store by `just card header`: notes go below the end marker.
//! Spellbreaker Behemoth {1}{R}{G}{G}
//! Creature — Beast, 5/5
//!
//! This spell can't be countered.
//! Creature spells you control with power 5 or greater can't be countered.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpellbreakerBehemoth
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
                filter: Filter::All(&[Filter::Types(Types::CREATURE), power_at_least(5)]),
            }),
            when: When::Never,
        }),
    ])
    .card();

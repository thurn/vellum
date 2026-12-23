// Generated from the card store by `just card header`: notes go below the end marker.
//! Frenzied Baloth {G}{G}
//! Creature — Beast, 3/2
//!
//! This spell can't be countered.
//! Trample, haste
//! Creature spells you control can't be countered.
//! Combat damage can't be prevented.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FrenziedBaloth
    .keywords(Keywords::TRAMPLE.union(Keywords::HASTE))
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
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::PreventDamage { combat_only: true },
            when: When::Never,
        }),
    ])
    .card();

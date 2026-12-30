// Generated from the card store by `just card header`: notes go below the end marker.
//! Gray Harbor Merfolk {1}{U}
//! Creature — Merfolk Rogue, 0/3
//!
//! This creature can't be blocked.
//! This creature gets +2/+0 as long as you control a commander that's a creature or planeswalker.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const COMMANDER_CREATURE_OR_PLANESWALKER: Objects = permanents(Filter::All(&[
    yours(),
    Filter::Commander,
    Filter::AnyOf(&[
        Filter::Types(Types::CREATURE),
        Filter::Types(Types::PLANESWALKER),
    ]),
]));

pub static CARD: CardDef = Printed::GrayHarborMerfolk
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::BeBlocked(Objects::This),
            when: When::AsUsual,
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(exists(&COMMANDER_CREATURE_OR_PLANESWALKER)),
            modifications: &[Modification::ModifyPt(2, 0)],
        }),
    ])
    .card();

// Generated from the card store by `just card header`: notes go below the end marker.
//! Hulk, Always Angry {5}{R}{R}
//! Legendary Creature — Gamma Berserker Hero, 9/9
//!
//! Trample
//! When Hulk enters, destroy all artifacts.
//! Hulk attacks each combat if able.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HulkAlwaysAngry
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        when_enters(&destroy(permanents(Filter::Types(Types::ARTIFACT)))),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::MustAttack(Objects::This),
            when: When::AsUsual,
        }),
    ])
    .card();

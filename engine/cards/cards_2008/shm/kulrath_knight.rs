// Generated from the card store by `just card header`: notes go below the end marker.
//! Kulrath Knight {3}{B/R}{B/R}
//! Creature — Elemental Knight, 3/3
//!
//! Flying
//! Wither (This deals damage to creatures in the form of -1/-1 counters.)
//! Creatures your opponents control with counters on them can't attack or block.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const WITH_COUNTERS: Objects = permanents(Filter::All(&[
    creature(),
    Filter::Whose(&Players::EachOpponent),
    with_any_counter(),
]));

pub static CARD: CardDef = Printed::KulrathKnight
    .keywords(Keywords::FLYING.union(Keywords::WITHER))
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::Attack(WITH_COUNTERS),
            when: When::Never,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Block(WITH_COUNTERS),
            when: When::Never,
        }),
    ])
    .card();

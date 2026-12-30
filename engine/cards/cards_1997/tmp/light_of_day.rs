// Generated from the card store by `just card header`: notes go below the end marker.
//! Light of Day {3}{W}
//! Enchantment
//!
//! Black creatures can't attack or block.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const BLACK_CREATURES: Objects = permanents(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Colors(Colors::BLACK),
]));

pub static CARD: CardDef = Printed::LightOfDay
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Attack(BLACK_CREATURES),
            when: When::Never,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Block(BLACK_CREATURES),
            when: When::Never,
        }),
    ])
    .card();

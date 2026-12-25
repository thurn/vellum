// Generated from the card store by `just card header`: notes go below the end marker.
//! Hellraiser Goblin {2}{R}
//! Creature — Goblin Berserker, 2/2
//!
//! Creatures you control have haste and attack each combat if able.
// End of the generated card header.
// Provisional (unread b38007f0f285, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HellraiserGoblin
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::HASTE)],
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::MustAttack(permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]))),
            when: When::AsUsual,
        })
        .in_paragraph_before(),
    ])
    .card();

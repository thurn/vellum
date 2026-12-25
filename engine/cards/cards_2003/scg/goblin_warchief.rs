// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Warchief {1}{R}{R}
//! Creature — Goblin Warrior, 2/2
//!
//! Goblin spells you cast cost {1} less to cast.
//! Goblins you control have haste.
// End of the generated card header.
// Provisional (unread 9ee54f68c1a8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoblinWarchief
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Subtype(Subtype::Goblin),
            SpellCost::Less(1),
        )),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Goblin),
            ])),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::HASTE)],
        }),
    ])
    .card();

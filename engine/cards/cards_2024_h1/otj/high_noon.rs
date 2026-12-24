// Generated from the card store by `just card header`: notes go below the end marker.
//! High Noon {1}{W}
//! Enchantment
//!
//! Each player can't cast more than one spell each turn.
//! {4}{R}, Sacrifice this enchantment: It deals 5 damage to any target.
// End of the generated card header.
// Provisional (unread 32437a1df667, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HighNoon
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::SpellCap {
                spells: Filter::Any,
                limit: 1,
            },
            when: When::Never,
        }),
        Ability::activated(Cost::of(mana("{4}{R}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(5)),
    ])
    .card();

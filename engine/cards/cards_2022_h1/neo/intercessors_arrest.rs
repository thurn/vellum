// Generated from the card store by `just card header`: notes go below the end marker.
//! Intercessor's Arrest {2}{W}
//! Enchantment — Aura
//!
//! Enchant permanent
//! Enchanted permanent can't attack, block, or crew Vehicles. Its activated abilities can't be
//! activated unless they're mana abilities.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IntercessorsArrest
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::Any)),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::AttackOrBlock(Objects::AttachedTo),
            when: When::Never,
        }),
        Ability::rule_change(&ATTACHED_CANT_CREW).in_paragraph_before(),
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::ActivateAbilities {
                sources: AbilitySources::AttachedTo,
                mana_abilities: false,
            },
            when: When::Never,
        })
        .in_paragraph_before(),
    ])
    .card();

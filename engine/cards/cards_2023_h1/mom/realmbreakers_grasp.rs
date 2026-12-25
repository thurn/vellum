// Generated from the card store by `just card header`: notes go below the end marker.
//! Realmbreaker's Grasp {1}{W}
//! Enchantment — Aura
//!
//! Enchant artifact or creature
//! Enchanted permanent can't attack or block, and its activated abilities can't be activated unless
//! they're mana abilities.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RealmbreakersGrasp
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::AnyOf(&[
            Filter::Types(Types::ARTIFACT),
            Filter::Types(Types::CREATURE),
        ]))),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::AttackOrBlock(Objects::AttachedTo),
            when: When::Never,
        }),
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

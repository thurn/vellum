// Generated from the card store by `just card header`: notes go below the end marker.
//! Detention Vortex {W}
//! Enchantment — Aura
//!
//! Enchant nonland permanent
//! Enchanted permanent can't attack or block, and its activated abilities can't be activated.
//! {3}: Destroy this Aura. Only your opponents may activate this ability and only as a sorcery.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DetentionVortex
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(nonland())),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::AttackOrBlock(Objects::AttachedTo),
            when: When::Never,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::ActivateAbilities {
                sources: AbilitySources::AttachedTo,
                mana_abilities: true,
            },
            when: When::Never,
        })
        .in_paragraph_before(),
        Ability::activated(Cost::mana(mana("{3}")))
            .effect(&destroy(this()))
            .as_a_sorcery()
            .opponents_only(),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();

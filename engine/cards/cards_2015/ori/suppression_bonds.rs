// Generated from the card store by `just card header`: notes go below the end marker.
//! Suppression Bonds {3}{W}
//! Enchantment — Aura
//!
//! Enchant nonland permanent
//! Enchanted permanent can't attack or block, and its activated abilities can't be activated.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SuppressionBonds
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
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();

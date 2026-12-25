// Generated from the card store by `just card header`: notes go below the end marker.
//! Lawmage's Binding {1}{W}{U}
//! Enchantment — Aura
//!
//! Flash
//! Enchant creature
//! Enchanted creature can't attack or block, and its activated abilities can't be activated.
// End of the generated card header.
// Provisional (unread feee6b3dd3a9, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LawmagesBinding
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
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

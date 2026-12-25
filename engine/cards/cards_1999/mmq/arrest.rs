// Generated from the card store by `just card header`: notes go below the end marker.
//! Arrest {2}{W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature can't attack or block, and its activated abilities can't be activated.
// End of the generated card header.
// Provisional (unread b3ba587b529a, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Arrest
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

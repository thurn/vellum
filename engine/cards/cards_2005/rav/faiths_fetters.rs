// Generated from the card store by `just card header`: notes go below the end marker.
//! Faith's Fetters {3}{W}
//! Enchantment — Aura
//!
//! Enchant permanent
//! When this Aura enters, you gain 4 life.
//! Enchanted permanent can't attack or block, and its activated abilities can't be activated unless
//! they're mana abilities.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FaithsFetters
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::Any)),
        when_enters(&gain_life(you(), 4)),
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
    .wordings(&[Wording::of(2).refers(&[(1, Reference::It)])])
    .card();

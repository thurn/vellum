// Generated from the card store by `just card header`: notes go below the end marker.
//! Trapped in the Tower {1}{W}
//! Enchantment — Aura
//!
//! Enchant creature without flying
//! Enchanted creature can't attack or block, and its activated abilities can't be activated.
// End of the generated card header.
// Provisional (unread 3a62c53500a7, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TrappedInTheTower
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Not(&Filter::Keywords(Keywords::FLYING)),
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
                mana_abilities: true,
            },
            when: When::Never,
        })
        .in_paragraph_before(),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();

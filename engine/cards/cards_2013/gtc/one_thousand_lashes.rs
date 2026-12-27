// Generated from the card store by `just card header`: notes go below the end marker.
//! One Thousand Lashes {2}{W}{B}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature can't attack or block, and its activated abilities can't be activated.
//! At the beginning of the upkeep of enchanted creature's controller, that player loses 1 life.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OneThousandLashes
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
        Ability::triggered(&Trigger::step(
            TurnStep::Upkeep,
            controller_of(Objects::AttachedTo),
        ))
        .effect(&lose_life(that_player(), 1)),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();

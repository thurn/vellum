// Generated from the card store by `just card header`: notes go below the end marker.
//! Arachnus Web {2}{G}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature can't attack or block, and its activated abilities can't be activated.
//! At the beginning of the end step, if enchanted creature's power is 4 or greater, destroy this
//! Aura.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const GROWN: Condition = Condition::Is(Objects::AttachedTo, power_at_least(4));

pub static CARD: CardDef = Printed::ArachnusWeb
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
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer))
            .only_if(&GROWN)
            .effect(&destroy(this())),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();

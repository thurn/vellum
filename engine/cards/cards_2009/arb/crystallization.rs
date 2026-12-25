// Generated from the card store by `just card header`: notes go below the end marker.
//! Crystallization {G/U}{W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature can't attack or block.
//! When enchanted creature becomes the target of a spell or ability, exile that creature.
// End of the generated card header.
// Provisional (unread f55a28fbef27, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Crystallization
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::AttackOrBlock(Objects::AttachedTo),
            when: When::Never,
        }),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::BecomesTarget,
                    vellum_card::Subject::AttachedTo,
                )
            },
        )
        .effect(&exile(that_card())),
    ])
    .wordings(&[Wording::of(2).refers(&[(1, Reference::That(ReferenceNoun::Creature))])])
    .card();

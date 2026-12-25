// Generated from the card store by `just card header`: notes go below the end marker.
//! Caught in the Brights {2}{W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature can't attack or block.
//! When a Vehicle you control attacks, exile enchanted creature.
// End of the generated card header.
// Provisional (unread 6c9b781ce75e, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Attacks,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Subtype(Subtype::Vehicle),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::CaughtInTheBrights
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::AttackOrBlock(Objects::AttachedTo),
            when: When::Never,
        }),
        Ability::triggered(&TRIGGER_0).effect(&exile(Objects::AttachedTo)),
    ])
    .card();

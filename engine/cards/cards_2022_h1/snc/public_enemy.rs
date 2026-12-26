// Generated from the card store by `just card header`: notes go below the end marker.
//! Public Enemy {2}{U}
//! Enchantment — Aura
//!
//! Enchant creature
//! All creatures attack enchanted creature's controller each combat if able.
//! When enchanted creature dies, draw a card.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PublicEnemy
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::rule_change(&RuleChange {
            players: Players::ControllerOf(Objects::AttachedTo),
            what: Governed::AttacksPlayerIfAble(permanents(creature())),
            when: When::AsUsual,
        }),
        Ability::triggered(
            &const { Trigger::of(TriggerEvent::Dies, vellum_card::Subject::AttachedTo) },
        )
        .effect(&draw(you(), 1)),
    ])
    .card();

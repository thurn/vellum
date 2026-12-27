// Generated from the card store by `just card header`: notes go below the end marker.
//! Curse of Stalked Prey {1}{R}
//! Enchantment — Aura Curse
//!
//! Enchant player
//! Whenever a creature deals combat damage to enchanted player, put a +1/+1 counter on that
//! creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CurseOfStalkedPrey
    .abilities(&[
        Ability::spell().target(&TargetSpec::player()),
        Ability::triggered(
            &const {
                Trigger::deals_damage_to(
                    vellum_card::Subject::A(creature()),
                    Players::Enchanted,
                    true,
                )
            },
        )
        .effect(&add_counters(Objects::TriggeredOn, CounterKind::PlusOne, 1)),
    ])
    .card();

// Generated from the card store by `just card header`: notes go below the end marker.
//! Deathbringer Thoctar {4}{B}{R}
//! Creature — Zombie Beast, 3/3
//!
//! Whenever another creature dies, you may put a +1/+1 counter on this creature.
//! Remove a +1/+1 counter from this creature: It deals 1 damage to any target.
// End of the generated card header.
// Provisional (unread 3257d18d25a5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeathbringerThoctar
    .abilities(&[
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Dies,
                    vellum_card::Subject::Another(Filter::Types(Types::CREATURE)),
                )
            },
        )
        .effect(&may(you(), &add_counters(this(), CounterKind::PlusOne, 1))),
        Ability::activated(Cost::of_parts(&[CostPart::remove(CounterKind::PlusOne)]))
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(1)),
    ])
    .card();

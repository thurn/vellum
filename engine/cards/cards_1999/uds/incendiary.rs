// Generated from the card store by `just card header`: notes go below the end marker.
//! Incendiary {R}
//! Enchantment — Aura
//!
//! Enchant creature
//! At the beginning of your upkeep, you may put a fuse counter on this Aura.
//! When enchanted creature dies, this Aura deals X damage to any target, where X is the number of
//! fuse counters on this Aura.
// End of the generated card header.
// Provisional (unread 36775426eb3b, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::Incendiary
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&may(you(), &add_counters(this(), CounterKind::Fuse, 1))),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Dies,
                    vellum_card::Subject::AttachedTo,
                )
            },
        )
        .where_x()
        .target(&TargetSpec::any_target())
        .effect(&Effect::DealDamage {
            to: Recipients::target(SpecIx::new(0)),
            amount: Amount::Counters(Objects::This, CounterKind::Fuse),
        }),
    ])
    .card();

// Generated from the card store by `just card header`: notes go below the end marker.
//! Yoke of the Damned {1}{B}
//! Enchantment — Aura
//!
//! Enchant creature
//! When a creature dies, destroy enchanted creature.
// End of the generated card header.
// Provisional (unread a16a1dfa7aa0, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::YokeOfTheDamned
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Dies,
                    vellum_card::Subject::A(Filter::Types(Types::CREATURE)),
                )
            },
        )
        .effect(&destroy(Objects::AttachedTo)),
    ])
    .card();

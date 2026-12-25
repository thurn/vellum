// Generated from the card store by `just card header`: notes go below the end marker.
//! Seismic Tutelage {3}{G}
//! Enchantment — Aura
//!
//! Enchant creature
//! When this Aura enters, put a +1/+1 counter on enchanted creature.
//! Whenever enchanted creature attacks, double the number of +1/+1 counters on it.
// End of the generated card header.
// Provisional (unread 20f44275bdd3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SeismicTutelage
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        when_enters(&add_counters(Objects::AttachedTo, CounterKind::PlusOne, 1)),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Attacks,
                    vellum_card::Subject::AttachedTo,
                )
            },
        )
        .effect(&double_counters(that_card(), CounterKind::PlusOne)),
    ])
    .card();

// Generated from the card store by `just card header`: notes go below the end marker.
//! Ferocity {1}{G}
//! Enchantment — Aura
//!
//! Enchant creature
//! Whenever enchanted creature blocks or becomes blocked, you may put a +1/+1 counter on it.
// End of the generated card header.
// Provisional (unread ceff6f6807bb, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Ferocity
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::BlocksOrBecomesBlocked { by: None },
                    vellum_card::Subject::AttachedTo,
                )
            },
        )
        .effect(&may(
            you(),
            &add_counters(Objects::AttachedTo, CounterKind::PlusOne, 1),
        )),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();

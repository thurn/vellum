// Generated from the card store by `just card header`: notes go below the end marker.
//! Elvish Archivist {1}{G}
//! Creature — Elf Artificer, 0/1
//!
//! Whenever one or more artifacts you control enter, put two +1/+1 counters on this creature. This
//! ability triggers only once each turn.
//! Whenever one or more enchantments you control enter, draw a card. This ability triggers only
//! once each turn.
// End of the generated card header.
// Provisional (unread b2475cae3587, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::ARTIFACT),
        Filter::Whose(&Players::You),
    ])),
)
.batched();
const TRIGGER_1: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::ENCHANTMENT),
        Filter::Whose(&Players::You),
    ])),
)
.batched();

pub static CARD: CardDef = Printed::ElvishArchivist
    .abilities(&[
        Ability::triggered(&TRIGGER_0)
            .triggers_once_each_turn()
            .effect(&add_counters(this(), CounterKind::PlusOne, 2)),
        Ability::triggered(&TRIGGER_1)
            .triggers_once_each_turn()
            .effect(&draw(you(), 1)),
    ])
    .card();

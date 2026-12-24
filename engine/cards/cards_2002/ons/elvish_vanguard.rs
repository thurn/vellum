// Generated from the card store by `just card header`: notes go below the end marker.
//! Elvish Vanguard {1}{G}
//! Creature — Elf Warrior, 1/1
//!
//! Whenever another Elf enters, put a +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (unread 8b3257466c05, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ElvishVanguard
    .abilities(&[Ability::triggered(
        &const {
            Trigger::of(
                vellum_card::TriggerEvent::Enters,
                vellum_card::Subject::Another(Filter::Subtype(Subtype::Elf)),
            )
        },
    )
    .effect(&add_counters(this(), CounterKind::PlusOne, 1))])
    .card();

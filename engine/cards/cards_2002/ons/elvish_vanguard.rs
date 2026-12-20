// Generated from the card store by `just card header`: notes go below the end marker.
//! Elvish Vanguard {1}{G}
//! Creature — Elf Warrior, 1/1
//!
//! Whenever another Elf enters, put a +1/+1 counter on this creature.
// End of the generated card header.
// Phase draft 8b3257466c05: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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

// Generated from the card store by `just card header`: notes go below the end marker.
//! Midnight Guard {2}{W}
//! Creature — Human Soldier, 2/3
//!
//! Whenever another creature enters, untap this creature.
// End of the generated card header.
// Phase draft 88387cd7ff2a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MidnightGuard
    .abilities(&[Ability::triggered(
        &const {
            Trigger::of(
                vellum_card::TriggerEvent::Enters,
                vellum_card::Subject::Another(Filter::Types(Types::CREATURE)),
            )
        },
    )
    .effect(&Effect::Untap(this()))])
    .card();

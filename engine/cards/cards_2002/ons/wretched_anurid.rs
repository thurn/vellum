// Generated from the card store by `just card header`: notes go below the end marker.
//! Wretched Anurid {1}{B}
//! Creature — Zombie Frog Beast, 3/3
//!
//! Whenever another creature enters, you lose 1 life.
// End of the generated card header.
// Phase draft 8831516b6c07: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WretchedAnurid
    .abilities(&[Ability::triggered(
        &const {
            Trigger::of(
                vellum_card::TriggerEvent::Enters,
                vellum_card::Subject::Another(Filter::Types(Types::CREATURE)),
            )
        },
    )
    .effect(&lose_life(you(), 1))])
    .card();

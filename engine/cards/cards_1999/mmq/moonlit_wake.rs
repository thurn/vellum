// Generated from the card store by `just card header`: notes go below the end marker.
//! Moonlit Wake {2}{W}
//! Enchantment
//!
//! Whenever a creature dies, you gain 1 life.
// End of the generated card header.
// Phase draft b8b743a50891: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MoonlitWake
    .abilities(&[Ability::triggered(
        &const {
            Trigger::of(
                vellum_card::TriggerEvent::Dies,
                vellum_card::Subject::A(Filter::Types(Types::CREATURE)),
            )
        },
    )
    .effect(&gain_life(you(), 1))])
    .card();

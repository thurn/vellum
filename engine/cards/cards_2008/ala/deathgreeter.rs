// Generated from the card store by `just card header`: notes go below the end marker.
//! Deathgreeter {B}
//! Creature — Human Shaman, 1/1
//!
//! Whenever another creature dies, you may gain 1 life.
// End of the generated card header.
// Phase draft e637ec09dee6: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Deathgreeter
    .abilities(&[Ability::triggered(
        &const {
            Trigger::of(
                vellum_card::TriggerEvent::Dies,
                vellum_card::Subject::Another(Filter::Types(Types::CREATURE)),
            )
        },
    )
    .effect(&may(you(), &gain_life(you(), 1)))])
    .card();

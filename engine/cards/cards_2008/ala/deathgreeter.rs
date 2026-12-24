// Generated from the card store by `just card header`: notes go below the end marker.
//! Deathgreeter {B}
//! Creature — Human Shaman, 1/1
//!
//! Whenever another creature dies, you may gain 1 life.
// End of the generated card header.
// Provisional (unread e637ec09dee6, rulings, ui): `just set debt` says what is left to settle.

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

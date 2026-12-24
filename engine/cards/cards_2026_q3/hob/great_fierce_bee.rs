// Generated from the card store by `just card header`: notes go below the end marker.
//! Great Fierce Bee {2}{B}
//! Creature — Insect, 2/2
//!
//! Flying
//! Whenever one or more other creatures die, scry 1. (Look at the top card of your library. You may
//! put that card on the bottom.)
// End of the generated card header.
// Provisional (unread b580fff68b63, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GreatFierceBee
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(
        &const {
            Trigger::of(
                vellum_card::TriggerEvent::Dies,
                vellum_card::Subject::Another(Filter::Types(Types::CREATURE)),
            )
            .batched()
        },
    )
    .effect(&scry(you(), 1))])
    .card();

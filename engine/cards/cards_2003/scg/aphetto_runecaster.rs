// Generated from the card store by `just card header`: notes go below the end marker.
//! Aphetto Runecaster {3}{U}
//! Creature — Human Wizard, 2/3
//!
//! Whenever a permanent is turned face up, you may draw a card.
// End of the generated card header.
// Provisional (unread 24525f0ff537, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AphettoRunecaster
    .abilities(&[Ability::triggered(
        &const {
            Trigger::of(
                TriggerEvent::TurnedFaceUp,
                vellum_card::Subject::A(Filter::Any),
            )
        },
    )
    .effect(&may(you(), &draw(you(), 1)))])
    .card();

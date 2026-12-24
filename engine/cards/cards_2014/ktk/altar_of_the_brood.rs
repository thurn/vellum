// Generated from the card store by `just card header`: notes go below the end marker.
//! Altar of the Brood {1}
//! Artifact
//!
//! Whenever another permanent you control enters, each opponent mills a card.
// End of the generated card header.
// Provisional (unread 98d4ebc41f00, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AltarOfTheBrood
    .abilities(&[Ability::triggered(
        &const {
            Trigger::of(
                vellum_card::TriggerEvent::Enters,
                vellum_card::Subject::Another(Filter::Whose(&Players::You)),
            )
        },
    )
    .effect(&mill(each_opponent(), 1))])
    .card();

// Generated from the card store by `just card header`: notes go below the end marker.
//! Altar of the Brood {1}
//! Artifact
//!
//! Whenever another permanent you control enters, each opponent mills a card.
// End of the generated card header.
// Phase draft 98d4ebc41f00: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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

// Generated from the card store by `just card header`: notes go below the end marker.
//! Pangosaur {2}{G}{G}
//! Creature — Dinosaur, 6/6
//!
//! Whenever a player plays a land, return this creature to its owner's hand.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Pangosaur
    .abilities(&[Ability::triggered(
        &const {
            Trigger::of(
                vellum_card::TriggerEvent::PlaysLand,
                vellum_card::Subject::A(Filter::Any),
            )
            .whose(Players::EachPlayer)
        },
    )
    .effect(&return_to_hand(this()))])
    .card();

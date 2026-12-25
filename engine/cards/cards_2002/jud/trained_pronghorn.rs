// Generated from the card store by `just card header`: notes go below the end marker.
//! Trained Pronghorn {1}{W}
//! Creature — Antelope, 1/1
//!
//! Discard a card: Prevent all damage that would be dealt to this creature this turn.
// End of the generated card header.
// Provisional (unread 0d327aeb4870, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TrainedPronghorn
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::discard(Filter::Any)])).effect(
            &prevent_damage(
                Recipients::Permanents(this()),
                Prevention::All,
                None,
                PreventSide::To,
                false,
            ),
        ),
    ])
    .card();

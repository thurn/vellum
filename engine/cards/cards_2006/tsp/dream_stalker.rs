// Generated from the card store by `just card header`: notes go below the end marker.
//! Dream Stalker {1}{U}
//! Creature — Illusion, 1/5
//!
//! When this creature enters, return a permanent you control to its owner's hand.
// End of the generated card header.
// Provisional (unread b12dc4b357d4, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DreamStalker
    .abilities(&[when_enters(&sequence(&[
        choose(
            you(),
            cards_in(Zone::Battlefield, &you(), Filter::Any),
            Prompt::new(Purpose::Choose)
                .most(1)
                .places(Place::Hand, Place::None),
        ),
        return_to_hand(those()),
    ]))])
    .card();

// Generated from the card store by `just card header`: notes go below the end marker.
//! Noggle Bridgebreaker {2}{U/R}{U/R}
//! Creature — Noggle Rogue, 4/3
//!
//! When this creature enters, return a land you control to its owner's hand.
// End of the generated card header.
// Provisional (unread e8b2d704f362, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NoggleBridgebreaker
    .abilities(&[when_enters(&sequence(&[
        choose(
            you(),
            cards_in(Zone::Battlefield, &you(), Filter::Types(Types::LAND)),
            Prompt::new(Purpose::Choose)
                .most(1)
                .places(Place::Hand, Place::None),
        ),
        return_to_hand(those()),
    ]))])
    .card();

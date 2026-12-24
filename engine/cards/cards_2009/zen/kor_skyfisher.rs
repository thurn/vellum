// Generated from the card store by `just card header`: notes go below the end marker.
//! Kor Skyfisher {1}{W}
//! Creature — Kor Soldier, 2/3
//!
//! Flying
//! When this creature enters, return a permanent you control to its owner's hand.
// End of the generated card header.
// Provisional (unread 78a13df937bd, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KorSkyfisher
    .keywords(Keywords::FLYING)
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

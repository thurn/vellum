// Generated from the card store by `just card header`: notes go below the end marker.
//! Aviary Mechanic {1}{W}
//! Creature — Dwarf Artificer, 2/2
//!
//! When this creature enters, you may return another permanent you control to its owner's hand.
// End of the generated card header.
// Provisional (unread 2eab424e5649, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AviaryMechanic
    .abilities(&[when_enters(&sequence(&[
        may_choose(
            you(),
            Objects::Other(&cards_in(Zone::Battlefield, &you(), Filter::Any)),
            Prompt::new(Purpose::Choose)
                .most(1)
                .places(Place::Hand, Place::None),
        ),
        return_to_hand(those()),
    ]))])
    .card();

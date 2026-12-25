// Generated from the card store by `just card header`: notes go below the end marker.
//! Yarok's Wavecrasher {3}{U}
//! Creature — Elemental, 4/4
//!
//! When this creature enters, return another creature you control to its owner's hand.
// End of the generated card header.
// Provisional (unread 9b20e9068edd, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::YaroksWavecrasher
    .abilities(&[when_enters(&sequence(&[
        choose(
            you(),
            Objects::Other(&cards_in(
                Zone::Battlefield,
                &you(),
                Filter::Types(Types::CREATURE),
            )),
            Prompt::new(Purpose::Choose)
                .most(1)
                .places(Place::Hand, Place::None),
        ),
        return_to_hand(those()),
    ]))])
    .card();

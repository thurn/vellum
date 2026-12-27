// Generated from the card store by `just card header`: notes go below the end marker.
//! Ambush Krotiq {5}{G}
//! Creature — Insect, 5/5
//!
//! Trample
//! When this creature enters, return another creature you control to its owner's hand.
// End of the generated card header.
// Provisional (unread 35970e7844fb, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AmbushKrotiq
    .keywords(Keywords::TRAMPLE)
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
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();

// Generated from the card store by `just card header`: notes go below the end marker.
//! Silver Drake {1}{W}{U}
//! Creature — Drake, 3/3
//!
//! Flying
//! When this creature enters, return a white or blue creature you control to its owner's hand.
// End of the generated card header.
// Provisional (unread 6a01c8a4fb99, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SilverDrake
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&sequence(&[
        choose(
            you(),
            cards_in(
                Zone::Battlefield,
                &you(),
                Filter::AnyOf(&[
                    Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Colors(Colors::WHITE),
                    ]),
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Colors(Colors::BLUE)]),
                ]),
            ),
            Prompt::new(Purpose::Choose)
                .most(1)
                .places(Place::Hand, Place::None),
        ),
        return_to_hand(those()),
    ]))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();

// Generated from the card store by `just card header`: notes go below the end marker.
//! Fleetfoot Panther {1}{G}{W}
//! Creature — Cat, 3/4
//!
//! Flash
//! When this creature enters, return a green or white creature you control to its owner's hand.
// End of the generated card header.
// Provisional (unread ca340a659e18, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FleetfootPanther
    .keywords(Keywords::FLASH)
    .abilities(&[when_enters(&sequence(&[
        choose(
            you(),
            cards_in(
                Zone::Battlefield,
                &you(),
                Filter::AnyOf(&[
                    Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Colors(Colors::GREEN),
                    ]),
                    Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Colors(Colors::WHITE),
                    ]),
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

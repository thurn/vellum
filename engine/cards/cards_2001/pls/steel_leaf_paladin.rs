// Generated from the card store by `just card header`: notes go below the end marker.
//! Steel Leaf Paladin {4}{G}{W}
//! Creature — Elf Knight, 4/4
//!
//! First strike
//! When this creature enters, return a green or white creature you control to its owner's hand.
// End of the generated card header.
// Provisional (unread c63aea5cc7fc, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SteelLeafPaladin
    .keywords(Keywords::FIRST_STRIKE)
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

// Generated from the card store by `just card header`: notes go below the end marker.
//! Marsh Crocodile {2}{U}{B}
//! Creature — Crocodile, 4/4
//!
//! When this creature enters, return a blue or black creature you control to its owner's hand.
//! When this creature enters, each player discards a card.
// End of the generated card header.
// Provisional (unread dea68e56145b, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MarshCrocodile
    .abilities(&[
        when_enters(&sequence(&[
            choose(
                you(),
                cards_in(
                    Zone::Battlefield,
                    &you(),
                    Filter::AnyOf(&[
                        Filter::All(&[
                            Filter::Types(Types::CREATURE),
                            Filter::Colors(Colors::BLUE),
                        ]),
                        Filter::All(&[
                            Filter::Types(Types::CREATURE),
                            Filter::Colors(Colors::BLACK),
                        ]),
                    ]),
                ),
                Prompt::new(Purpose::Choose)
                    .most(1)
                    .places(Place::Hand, Place::None),
            ),
            return_to_hand(those()),
        ])),
        when_enters(&discard(each_player(), 1)),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();

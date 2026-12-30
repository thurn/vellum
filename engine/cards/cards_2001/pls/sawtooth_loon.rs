// Generated from the card store by `just card header`: notes go below the end marker.
//! Sawtooth Loon {2}{W}{U}
//! Creature — Bird, 2/2
//!
//! Flying
//! When this creature enters, return a white or blue creature you control to its owner's hand.
//! When this creature enters, draw two cards, then put two cards from your hand on the bottom of
//! your library.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PickLimit;

pub static CARD: CardDef = Printed::SawtoothLoon
    .keywords(Keywords::FLYING)
    .abilities(&[
        when_enters(&sequence(&[
            choose(
                you(),
                cards_in(
                    Zone::Battlefield,
                    &you(),
                    Filter::AnyOf(&[
                        Filter::All(&[creature(), Filter::Colors(Colors::WHITE)]),
                        Filter::All(&[creature(), Filter::Colors(Colors::BLUE)]),
                    ]),
                ),
                Prompt::new(Purpose::Choose)
                    .most(1)
                    .places(Place::Hand, Place::None),
            ),
            return_to_hand(those()),
        ])),
        when_enters(&sequence(&[
            draw(you(), 2),
            Effect::ChooseCards {
                player: you(),
                among: cards_in(Zone::Hand, &Players::You, Filter::Any),
                count: Amount::Fixed(2),
                limit: PickLimit::Exactly,
                prompt: Prompt::new(Purpose::PutOnBottom),
            },
            put_into_library(those(), LibraryPosition::Bottom),
        ])),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();

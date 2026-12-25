// Generated from the card store by `just card header`: notes go below the end marker.
//! Razing Snidd {4}{B}{R}
//! Creature — Beast, 3/3
//!
//! When this creature enters, return a black or red creature you control to its owner's hand.
//! When this creature enters, each player sacrifices a land of their choice.
// End of the generated card header.
// Provisional (unread 2b1a880be3f9, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RazingSnidd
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
                            Filter::Colors(Colors::BLACK),
                        ]),
                        Filter::All(&[Filter::Types(Types::CREATURE), Filter::Colors(Colors::RED)]),
                    ]),
                ),
                Prompt::new(Purpose::Choose)
                    .most(1)
                    .places(Place::Hand, Place::None),
            ),
            return_to_hand(those()),
        ])),
        when_enters(&sacrifice_chosen(
            each_player(),
            Filter::Types(Types::LAND),
            1,
        )),
    ])
    .card();

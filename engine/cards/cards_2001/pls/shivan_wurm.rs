// Generated from the card store by `just card header`: notes go below the end marker.
//! Shivan Wurm {3}{R}{G}
//! Creature — Wurm, 7/7
//!
//! Trample
//! When this creature enters, return a red or green creature you control to its owner's hand.
// End of the generated card header.
// Provisional (unread 5287caf074de, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShivanWurm
    .keywords(Keywords::TRAMPLE)
    .abilities(&[when_enters(&sequence(&[
        choose(
            you(),
            cards_in(
                Zone::Battlefield,
                &you(),
                Filter::AnyOf(&[
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Colors(Colors::RED)]),
                    Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Colors(Colors::GREEN),
                    ]),
                ]),
            ),
            Prompt::new(Purpose::Choose)
                .most(1)
                .places(Place::Hand, Place::None),
        ),
        return_to_hand(those()),
    ]))])
    .card();

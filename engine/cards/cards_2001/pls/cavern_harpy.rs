// Generated from the card store by `just card header`: notes go below the end marker.
//! Cavern Harpy {U}{B}
//! Creature — Harpy Beast, 2/1
//!
//! Flying
//! When this creature enters, return a blue or black creature you control to its owner's hand.
//! Pay 1 life: Return this creature to its owner's hand.
// End of the generated card header.
// Provisional (unread 08798b5b9863, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CavernHarpy
    .keywords(Keywords::FLYING)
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
        Ability::activated(Cost::of_parts(&[CostPart::Life(1)])).effect(&return_to_hand(this())),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(1, Reference::It)]),
        Wording::of(1).refers(&[(1, Reference::It)]),
    ])
    .card();

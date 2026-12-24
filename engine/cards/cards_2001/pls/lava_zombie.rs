// Generated from the card store by `just card header`: notes go below the end marker.
//! Lava Zombie {1}{B}{R}
//! Creature — Zombie, 4/3
//!
//! When this creature enters, return a black or red creature you control to its owner's hand.
//! {2}: This creature gets +1/+0 until end of turn.
// End of the generated card header.
// Provisional (unread f766223c7ff3, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LavaZombie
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
        Ability::activated(Cost::mana(mana("{2}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        )),
    ])
    .card();

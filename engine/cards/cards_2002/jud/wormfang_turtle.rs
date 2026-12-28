// Generated from the card store by `just card header`: notes go below the end marker.
//! Wormfang Turtle {2}{U}
//! Creature — Nightmare Turtle Beast, 2/4
//!
//! When this creature enters, exile a land you control.
//! When this creature leaves the battlefield, return the exiled card to the battlefield under its
//! owner's control.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WormfangTurtle
    .abilities(&[
        when_enters(&sequence(&[
            choose_cards_among(
                you(),
                permanents(Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Whose(&Players::You),
                ])),
                1,
            ),
            exile_linked(those()),
        ])),
        Ability::triggered(&Trigger::LEAVES).effect(&return_to_battlefield(exiled_with_this())),
    ])
    .card();

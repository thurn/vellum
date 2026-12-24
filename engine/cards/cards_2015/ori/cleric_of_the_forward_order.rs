// Generated from the card store by `just card header`: notes go below the end marker.
//! Cleric of the Forward Order {1}{W}
//! Creature — Human Cleric, 2/2
//!
//! When this creature enters, you gain 2 life for each creature you control named Cleric of the
//! Forward Order.
// End of the generated card header.
// Provisional (unread 60c49360462c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ClericOfTheForwardOrder
    .abilities(&[when_enters(&Effect::GainLife {
        player: you(),
        amount: Amount::Times(
            2,
            &Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Named("Cleric of the Forward Order"),
            ]))),
        ),
    })])
    .card();

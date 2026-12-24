// Generated from the card store by `just card header`: notes go below the end marker.
//! Goldnight Redeemer {4}{W}{W}
//! Creature — Angel, 4/4
//!
//! Flying
//! When this creature enters, you gain 2 life for each other creature you control.
// End of the generated card header.
// Provisional (unread cf132f9b97b8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoldnightRedeemer
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&Effect::GainLife {
        player: you(),
        amount: Amount::Times(
            2,
            &Amount::Count(&Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])))),
        ),
    })])
    .card();

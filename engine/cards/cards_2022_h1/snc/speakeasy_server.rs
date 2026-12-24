// Generated from the card store by `just card header`: notes go below the end marker.
//! Speakeasy Server {4}{W}
//! Creature — Bird Citizen, 3/3
//!
//! Flying
//! When this creature enters, you gain 1 life for each other creature you control.
// End of the generated card header.
// Provisional (unread cb55a36e93ff, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpeakeasyServer
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&Effect::GainLife {
        player: you(),
        amount: Amount::Count(&Objects::Other(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])))),
    })])
    .card();

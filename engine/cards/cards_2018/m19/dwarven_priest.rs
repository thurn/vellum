// Generated from the card store by `just card header`: notes go below the end marker.
//! Dwarven Priest {3}{W}
//! Creature — Dwarf Cleric, 2/4
//!
//! When this creature enters, you gain 1 life for each creature you control.
// End of the generated card header.
// Provisional (unread 14427482456d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DwarvenPriest
    .abilities(&[when_enters(&Effect::GainLife {
        player: you(),
        amount: Amount::Count(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ]))),
    })])
    .card();

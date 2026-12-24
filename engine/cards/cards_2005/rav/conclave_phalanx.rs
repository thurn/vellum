// Generated from the card store by `just card header`: notes go below the end marker.
//! Conclave Phalanx {4}{W}
//! Creature — Human Soldier, 2/4
//!
//! Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell
//! pays for {1} or one mana of that creature's color.)
//! When this creature enters, you gain 1 life for each creature you control.
// End of the generated card header.
// Provisional (unread d1f021d7f05a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ConclavePhalanx
    .keywords(Keywords::CONVOKE)
    .abilities(&[when_enters(&Effect::GainLife {
        player: you(),
        amount: Amount::Count(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ]))),
    })])
    .card();

// Generated from the card store by `just card header`: notes go below the end marker.
//! Armorcraft Judge {3}{G}
//! Creature — Elf Artificer, 3/3
//!
//! When this creature enters, draw a card for each creature you control with a +1/+1 counter on it.
// End of the generated card header.
// Provisional (unread a2e4f8876c77, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArmorcraftJudge
    .abilities(&[when_enters(&Effect::Draw {
        player: you(),
        count: Amount::Count(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            with_counter(CounterKind::PlusOne),
        ]))),
    })])
    .card();

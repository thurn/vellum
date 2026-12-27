// Generated from the card store by `just card header`: notes go below the end marker.
//! Rubblebelt Raiders {1}{R/G}{R/G}{R/G}
//! Creature — Human Warrior, 3/3
//!
//! Whenever this creature attacks, put a +1/+1 counter on it for each attacking creature you
//! control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RubblebeltRaiders
    .abilities(&[whenever_attacks(&Effect::AddCounters {
        objects: this(),
        kind: CounterKind::PlusOne,
        count: Amount::Count(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Attacking,
        ]))),
    })])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();

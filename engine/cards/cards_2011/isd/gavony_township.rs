// Generated from the card store by `just card header`: notes go below the end marker.
//! Gavony Township
//! Land
//!
//! {T}: Add {C}.
//! {2}{G}{W}, {T}: Put a +1/+1 counter on each creature you control.
// End of the generated card header.
// Phase draft 2a040d7aa455: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GavonyTownship
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(mana("{2}{G}{W}"), &[CostPart::TAP])).effect(&add_counters(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            CounterKind::PlusOne,
            1,
        )),
    ])
    .card();

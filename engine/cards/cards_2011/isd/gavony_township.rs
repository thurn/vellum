// Generated from the card store by `just card header`: notes go below the end marker.
//! Gavony Township
//! Land
//!
//! {T}: Add {C}.
//! {2}{G}{W}, {T}: Put a +1/+1 counter on each creature you control.
// End of the generated card header.
// Provisional (unread 2a040d7aa455, rulings, ui): `just set debt` says what is left to settle.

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

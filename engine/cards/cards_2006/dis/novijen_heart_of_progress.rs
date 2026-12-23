// Generated from the card store by `just card header`: notes go below the end marker.
//! Novijen, Heart of Progress
//! Land
//!
//! {T}: Add {C}.
//! {G}{U}, {T}: Put a +1/+1 counter on each creature that entered this turn.
// End of the generated card header.
// Phase draft 8a287985b03d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NovijenHeartOfProgress
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(mana("{G}{U}"), &[CostPart::TAP])).effect(&add_counters(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::EnteredThisTurn,
            ])),
            CounterKind::PlusOne,
            1,
        )),
    ])
    .card();

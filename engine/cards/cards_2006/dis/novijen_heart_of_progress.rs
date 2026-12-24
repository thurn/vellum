// Generated from the card store by `just card header`: notes go below the end marker.
//! Novijen, Heart of Progress
//! Land
//!
//! {T}: Add {C}.
//! {G}{U}, {T}: Put a +1/+1 counter on each creature that entered this turn.
// End of the generated card header.
// Provisional (unread 8a287985b03d, rulings, ui): `just set debt` says what is left to settle.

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

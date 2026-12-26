// Generated from the card store by `just card header`: notes go below the end marker.
//! Calciform Pools
//! Land
//!
//! {T}: Add {C}.
//! {1}, {T}: Put a storage counter on this land.
//! {1}, Remove X storage counters from this land: Add X mana in any combination of {W} and/or {U}.
// End of the generated card header.
// Provisional (unread 9af66c177a48, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CalciformPools
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP])).effect(&add_counters(
            this(),
            CounterKind::Storage,
            1,
        )),
        Ability::mana_of(
            Cost::of(mana("{1}"), &[CostPart::remove_x(CounterKind::Storage)]),
            &[Term::counted_each_of(
                (1 << ManaColor::White.index()) | (1 << ManaColor::Blue.index()),
                Amount::X,
            )],
        ),
    ])
    .card();

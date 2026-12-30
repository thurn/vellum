// Generated from the card store by `just card header`: notes go below the end marker.
//! Mage-Ring Network
//! Land
//!
//! {T}: Add {C}.
//! {1}, {T}: Put a storage counter on this land.
//! {T}, Remove any number of storage counters from this land: Add {C} for each storage counter
//! removed this way.
// End of the generated card header.
// Provisional (unread 562fcfae5fcb, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MageRingNetwork
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP])).effect(&add_counters(
            this(),
            CounterKind::Storage,
            1,
        )),
        Ability::mana_of(
            Cost::of_parts(&[
                CostPart::TAP,
                CostPart::remove_any_number(CounterKind::Storage),
            ]),
            &[Term::counted(
                ManaColor::Colorless,
                Amount::Paid(PaidAmount::CountersPaid),
            )],
        ),
    ])
    .card();

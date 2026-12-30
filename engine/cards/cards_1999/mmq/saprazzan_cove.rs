// Generated from the card store by `just card header`: notes go below the end marker.
//! Saprazzan Cove
//! Land
//!
//! This land enters tapped.
//! {T}: Put a storage counter on this land.
//! {T}, Remove any number of storage counters from this land: Add {U} for each storage counter
//! removed this way.
// End of the generated card header.
// Provisional (unread aa8217f78fce, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SaprazzanCove
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::activated(Cost::TAP).effect(&add_counters(this(), CounterKind::Storage, 1)),
        Ability::mana_of(
            Cost::of_parts(&[
                CostPart::TAP,
                CostPart::remove_any_number(CounterKind::Storage),
            ]),
            &[Term::counted(
                ManaColor::Blue,
                Amount::Paid(PaidAmount::CountersPaid),
            )],
        ),
    ])
    .card();

// Generated from the card store by `just card header`: notes go below the end marker.
//! Subterranean Hangar
//! Land
//!
//! This land enters tapped.
//! {T}: Put a storage counter on this land.
//! {T}, Remove any number of storage counters from this land: Add {B} for each storage counter
//! removed this way.
// End of the generated card header.
// Provisional (unread d94740676b88, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SubterraneanHangar
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::activated(Cost::TAP).effect(&add_counters(this(), CounterKind::Storage, 1)),
        Ability::mana_of(
            Cost::of_parts(&[
                CostPart::TAP,
                CostPart::remove_any_number(CounterKind::Storage),
            ]),
            &[Term::counted(
                ManaColor::Black,
                Amount::Paid(PaidAmount::CountersPaid),
            )],
        ),
    ])
    .card();

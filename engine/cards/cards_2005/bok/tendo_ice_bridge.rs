// Generated from the card store by `just card header`: notes go below the end marker.
//! Tendo Ice Bridge
//! Land
//!
//! This land enters with a charge counter on it.
//! {T}: Add {C}.
//! {T}, Remove a charge counter from this land: Add one mana of any color.
// End of the generated card header.
// Provisional (unread 9d1d7e8fb5e9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TendoIceBridge
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::Charge,
            &Amount::Fixed(1),
        )),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::mana(
            Cost::of_parts(&[CostPart::TAP, CostPart::remove(CounterKind::Charge)]),
            ManaSet::any_color(1),
        ),
    ])
    .card();

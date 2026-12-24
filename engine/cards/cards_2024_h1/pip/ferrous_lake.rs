// Generated from the card store by `just card header`: notes go below the end marker.
//! Ferrous Lake
//! Land
//!
//! {1}, {T}: Add {U}{R}.
// End of the generated card header.
// Provisional (unread d2e86836d28f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FerrousLake
    .abilities(&[Ability::mana_of(
        Cost::of(mana("{1}"), &[CostPart::TAP]),
        &[Term::one(ManaColor::Blue), Term::one(ManaColor::Red)],
    )])
    .card();

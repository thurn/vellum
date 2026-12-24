// Generated from the card store by `just card header`: notes go below the end marker.
//! Darkwater Catacombs
//! Land
//!
//! {1}, {T}: Add {U}{B}.
// End of the generated card header.
// Provisional (unread 748dc1544a6b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DarkwaterCatacombs
    .abilities(&[Ability::mana_of(
        Cost::of(mana("{1}"), &[CostPart::TAP]),
        &[Term::one(ManaColor::Blue), Term::one(ManaColor::Black)],
    )])
    .card();

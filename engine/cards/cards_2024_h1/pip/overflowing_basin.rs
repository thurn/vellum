// Generated from the card store by `just card header`: notes go below the end marker.
//! Overflowing Basin
//! Land
//!
//! {1}, {T}: Add {G}{U}.
// End of the generated card header.
// Provisional (unread 42fb5bc534b8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OverflowingBasin
    .abilities(&[Ability::mana_of(
        Cost::of(mana("{1}"), &[CostPart::TAP]),
        &[Term::one(ManaColor::Green), Term::one(ManaColor::Blue)],
    )])
    .card();

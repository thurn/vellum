// Generated from the card store by `just card header`: notes go below the end marker.
//! Desolate Mire
//! Land
//!
//! {1}, {T}: Add {W}{B}.
// End of the generated card header.
// Provisional (unread afdce7ddcaaf, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DesolateMire
    .abilities(&[Ability::mana_of(
        Cost::of(mana("{1}"), &[CostPart::TAP]),
        &[Term::one(ManaColor::White), Term::one(ManaColor::Black)],
    )])
    .card();

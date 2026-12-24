// Generated from the card store by `just card header`: notes go below the end marker.
//! Wizards' School
//! Land
//!
//! {T}: Add {C}.
//! {1}, {T}: Add {U}.
//! {2}, {T}: Add {W} or {B}.
// End of the generated card header.
// Provisional (unread 066eb95caabd, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WizardsSchool
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::mana(
            Cost::of(mana("{1}"), &[CostPart::TAP]),
            ManaSet::one(ManaColor::Blue),
        ),
        Ability::mana(
            Cost::of(mana("{2}"), &[CostPart::TAP]),
            ManaSet {
                colors: 0b00_0101,
                amount: 1,
            },
        ),
    ])
    .card();

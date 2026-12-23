// Generated from the card store by `just card header`: notes go below the end marker.
//! Wizards' School
//! Land
//!
//! {T}: Add {C}.
//! {1}, {T}: Add {U}.
//! {2}, {T}: Add {W} or {B}.
// End of the generated card header.
// Phase draft 066eb95caabd: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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

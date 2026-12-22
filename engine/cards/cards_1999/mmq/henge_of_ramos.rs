// Generated from the card store by `just card header`: notes go below the end marker.
//! Henge of Ramos
//! Land
//!
//! {T}: Add {C}.
//! {2}, {T}: Add one mana of any color.
// End of the generated card header.
// Phase draft 35788bb4f2f3: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HengeOfRamos
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::mana(
            Cost::of(mana("{2}"), &[CostPart::TAP]),
            ManaSet::any_color(1),
        ),
    ])
    .card();

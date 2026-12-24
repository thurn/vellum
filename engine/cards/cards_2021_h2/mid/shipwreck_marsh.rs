// Generated from the card store by `just card header`: notes go below the end marker.
//! Shipwreck Marsh
//! Land
//!
//! This land enters tapped unless you control two or more other lands.
//! {T}: Add {U} or {B}.
// End of the generated card header.
// Provisional (unread 75ac4ec3fae4, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShipwreckMarsh
    .abilities(&[
        Ability::replacing(&Replacement::enters_tapped_unless_you_control(
            2,
            &Filter::Types(Types::LAND),
        )),
        Ability::tap_for_mana(ManaSet {
            colors: 0b00_0110,
            amount: 1,
        }),
    ])
    .card();

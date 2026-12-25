// Generated from the card store by `just card header`: notes go below the end marker.
//! Deathcap Glade
//! Land
//!
//! This land enters tapped unless you control two or more other lands.
//! {T}: Add {B} or {G}.
// End of the generated card header.
// Provisional (unread 7102e285a750, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeathcapGlade
    .abilities(&[
        Ability::replacing(&Replacement::enters_tapped_unless_you_control(
            2,
            &Filter::Types(Types::LAND),
        )),
        Ability::tap_for_mana(ManaSet {
            colors: 0b01_0100,
            amount: 1,
        }),
    ])
    .card();

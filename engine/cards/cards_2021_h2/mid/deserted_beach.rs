// Generated from the card store by `just card header`: notes go below the end marker.
//! Deserted Beach
//! Land
//!
//! This land enters tapped unless you control two or more other lands.
//! {T}: Add {W} or {U}.
// End of the generated card header.
// Provisional (unread 8a1e504ecb51, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DesertedBeach
    .abilities(&[
        Ability::replacing(&Replacement::enters_tapped_unless_you_control(
            2,
            &Filter::Types(Types::LAND),
        )),
        Ability::tap_for_mana(ManaSet {
            colors: 0b00_0011,
            amount: 1,
        }),
    ])
    .card();

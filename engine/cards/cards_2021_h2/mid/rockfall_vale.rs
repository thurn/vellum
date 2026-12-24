// Generated from the card store by `just card header`: notes go below the end marker.
//! Rockfall Vale
//! Land
//!
//! This land enters tapped unless you control two or more other lands.
//! {T}: Add {R} or {G}.
// End of the generated card header.
// Provisional (unread 478ea8cf2776, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RockfallVale
    .abilities(&[
        Ability::replacing(&Replacement::enters_tapped_unless_you_control(
            2,
            &Filter::Types(Types::LAND),
        )),
        Ability::tap_for_mana(ManaSet {
            colors: 0b01_1000,
            amount: 1,
        }),
    ])
    .card();

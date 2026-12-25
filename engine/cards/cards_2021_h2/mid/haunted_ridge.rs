// Generated from the card store by `just card header`: notes go below the end marker.
//! Haunted Ridge
//! Land
//!
//! This land enters tapped unless you control two or more other lands.
//! {T}: Add {B} or {R}.
// End of the generated card header.
// Provisional (unread a1f5d4bd44ff, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HauntedRidge
    .abilities(&[
        Ability::replacing(&Replacement::enters_tapped_unless_you_control(
            2,
            &Filter::Types(Types::LAND),
        )),
        Ability::tap_for_mana(ManaSet {
            colors: 0b00_1100,
            amount: 1,
        }),
    ])
    .card();

// Generated from the card store by `just card header`: notes go below the end marker.
//! Innovative Commons
//! Land
//!
//! This land enters tapped unless you control a planeswalker.
//! {T}: Add {U} or {R}.
// End of the generated card header.
// Provisional (unread b102e24018b0, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InnovativeCommons
    .abilities(&[
        Ability::replacing(&Replacement::enters_tapped_unless_you_control(
            1,
            &Filter::Types(Types::PLANESWALKER),
        )),
        Ability::tap_for_mana(ManaSet {
            colors: 0b00_1010,
            amount: 1,
        }),
    ])
    .card();

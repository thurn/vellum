// Generated from the card store by `just card header`: notes go below the end marker.
//! Dedicated Commons
//! Land
//!
//! This land enters tapped unless you control a planeswalker.
//! {T}: Add {R} or {W}.
// End of the generated card header.
// Provisional (unread fc6dcf5b075a, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DedicatedCommons
    .abilities(&[
        Ability::replacing(&Replacement::enters_tapped_unless_you_control(
            1,
            &Filter::Types(Types::PLANESWALKER),
        )),
        Ability::tap_for_mana(ManaSet {
            colors: 0b00_1001,
            amount: 1,
        }),
    ])
    .card();

// Generated from the card store by `just card header`: notes go below the end marker.
//! Clifftop Retreat
//! Land
//!
//! This land enters tapped unless you control a Mountain or a Plains.
//! {T}: Add {R} or {W}.
// End of the generated card header.
// Provisional (unread 00597f8de3b1, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ClifftopRetreat
    .abilities(&[
        Ability::replacing(&Replacement::enters_tapped_unless_you_control(
            1,
            &Filter::AnyOf(&[
                Filter::Subtype(Subtype::Mountain),
                Filter::Subtype(Subtype::Plains),
            ]),
        )),
        Ability::tap_for_mana(ManaSet {
            colors: 0b00_1001,
            amount: 1,
        }),
    ])
    .card();

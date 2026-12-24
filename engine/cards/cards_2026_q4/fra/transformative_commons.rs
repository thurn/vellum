// Generated from the card store by `just card header`: notes go below the end marker.
//! Transformative Commons
//! Land
//!
//! This land enters tapped unless you control a planeswalker.
//! {T}: Add {G} or {U}.
// End of the generated card header.
// Provisional (unread aae736488a69, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TransformativeCommons
    .abilities(&[
        Ability::replacing(&Replacement::enters_tapped_unless_you_control(
            1,
            &Filter::Types(Types::PLANESWALKER),
        )),
        Ability::tap_for_mana(ManaSet {
            colors: 0b01_0010,
            amount: 1,
        }),
    ])
    .card();

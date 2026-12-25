// Generated from the card store by `just card header`: notes go below the end marker.
//! Konstrari Annex
//! Land
//!
//! This land enters tapped unless you control a planeswalker.
//! {T}: Add {R} or {G}.
// End of the generated card header.
// Provisional (unread 406838c61fd2, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KonstrariAnnex
    .abilities(&[
        Ability::replacing(&Replacement::enters_tapped_unless_you_control(
            1,
            &Filter::Types(Types::PLANESWALKER),
        )),
        Ability::tap_for_mana(ManaSet {
            colors: 0b01_1000,
            amount: 1,
        }),
    ])
    .card();

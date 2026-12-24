// Generated from the card store by `just card header`: notes go below the end marker.
//! Stingerquill Annex
//! Land
//!
//! This land enters tapped unless you control a planeswalker.
//! {T}: Add {B} or {R}.
// End of the generated card header.
// Provisional (unread 5522ceea14b6, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StingerquillAnnex
    .abilities(&[
        Ability::replacing(&Replacement::enters_tapped_unless_you_control(
            1,
            &Filter::Types(Types::PLANESWALKER),
        )),
        Ability::tap_for_mana(ManaSet {
            colors: 0b00_1100,
            amount: 1,
        }),
    ])
    .card();

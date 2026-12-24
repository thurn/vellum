// Generated from the card store by `just card header`: notes go below the end marker.
//! Theorix Annex
//! Land
//!
//! This land enters tapped unless you control a planeswalker.
//! {T}: Add {U} or {B}.
// End of the generated card header.
// Provisional (unread d3142ba834c3, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TheorixAnnex
    .abilities(&[
        Ability::replacing(&Replacement::enters_tapped_unless_you_control(
            1,
            &Filter::Types(Types::PLANESWALKER),
        )),
        Ability::tap_for_mana(ManaSet {
            colors: 0b00_0110,
            amount: 1,
        }),
    ])
    .card();

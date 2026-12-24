// Generated from the card store by `just card header`: notes go below the end marker.
//! Vigorbloom Annex
//! Land
//!
//! This land enters tapped unless you control a planeswalker.
//! {T}: Add {G} or {W}.
// End of the generated card header.
// Provisional (unread aaaf7be45379, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VigorbloomAnnex
    .abilities(&[
        Ability::replacing(&Replacement::enters_tapped_unless_you_control(
            1,
            &Filter::Types(Types::PLANESWALKER),
        )),
        Ability::tap_for_mana(ManaSet {
            colors: 0b01_0001,
            amount: 1,
        }),
    ])
    .card();

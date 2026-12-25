// Generated from the card store by `just card header`: notes go below the end marker.
//! Fatehold Annex
//! Land
//!
//! This land enters tapped unless you control a planeswalker.
//! {T}: Add {W} or {U}.
// End of the generated card header.
// Provisional (unread 8637404ee6cd, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FateholdAnnex
    .abilities(&[
        Ability::replacing(&Replacement::enters_tapped_unless_you_control(
            1,
            &Filter::Types(Types::PLANESWALKER),
        )),
        Ability::tap_for_mana(ManaSet {
            colors: 0b00_0011,
            amount: 1,
        }),
    ])
    .card();

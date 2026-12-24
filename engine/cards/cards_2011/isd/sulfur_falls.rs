// Generated from the card store by `just card header`: notes go below the end marker.
//! Sulfur Falls
//! Land
//!
//! This land enters tapped unless you control an Island or a Mountain.
//! {T}: Add {U} or {R}.
// End of the generated card header.
// Provisional (unread c491dd0a090c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SulfurFalls
    .abilities(&[
        Ability::replacing(&Replacement::enters_tapped_unless_you_control(
            1,
            &Filter::AnyOf(&[
                Filter::Subtype(Subtype::Island),
                Filter::Subtype(Subtype::Mountain),
            ]),
        )),
        Ability::tap_for_mana(ManaSet {
            colors: 0b00_1010,
            amount: 1,
        }),
    ])
    .card();

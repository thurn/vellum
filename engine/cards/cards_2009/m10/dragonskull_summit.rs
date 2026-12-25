// Generated from the card store by `just card header`: notes go below the end marker.
//! Dragonskull Summit
//! Land
//!
//! This land enters tapped unless you control a Swamp or a Mountain.
//! {T}: Add {B} or {R}.
// End of the generated card header.
// Provisional (unread ad304dc86e3c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DragonskullSummit
    .abilities(&[
        Ability::replacing(&Replacement::enters_tapped_unless_you_control(
            1,
            &Filter::AnyOf(&[
                Filter::Subtype(Subtype::Swamp),
                Filter::Subtype(Subtype::Mountain),
            ]),
        )),
        Ability::tap_for_mana(ManaSet {
            colors: 0b00_1100,
            amount: 1,
        }),
    ])
    .card();

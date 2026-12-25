// Generated from the card store by `just card header`: notes go below the end marker.
//! Drowned Catacomb
//! Land
//!
//! This land enters tapped unless you control an Island or a Swamp.
//! {T}: Add {U} or {B}.
// End of the generated card header.
// Provisional (unread 640bc352bc3c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DrownedCatacomb
    .abilities(&[
        Ability::replacing(&Replacement::enters_tapped_unless_you_control(
            1,
            &Filter::AnyOf(&[
                Filter::Subtype(Subtype::Island),
                Filter::Subtype(Subtype::Swamp),
            ]),
        )),
        Ability::tap_for_mana(ManaSet {
            colors: 0b00_0110,
            amount: 1,
        }),
    ])
    .card();

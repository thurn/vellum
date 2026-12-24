// Generated from the card store by `just card header`: notes go below the end marker.
//! Rootbound Crag
//! Land
//!
//! This land enters tapped unless you control a Mountain or a Forest.
//! {T}: Add {R} or {G}.
// End of the generated card header.
// Provisional (unread cc01df6b49c4, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RootboundCrag
    .abilities(&[
        Ability::replacing(&Replacement::enters_tapped_unless_you_control(
            1,
            &Filter::AnyOf(&[
                Filter::Subtype(Subtype::Mountain),
                Filter::Subtype(Subtype::Forest),
            ]),
        )),
        Ability::tap_for_mana(ManaSet {
            colors: 0b01_1000,
            amount: 1,
        }),
    ])
    .card();

// Generated from the card store by `just card header`: notes go below the end marker.
//! Woodland Cemetery
//! Land
//!
//! This land enters tapped unless you control a Swamp or a Forest.
//! {T}: Add {B} or {G}.
// End of the generated card header.
// Provisional (unread 6a7106a9518d, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WoodlandCemetery
    .abilities(&[
        Ability::replacing(&Replacement::enters_tapped_unless_you_control(
            1,
            &Filter::AnyOf(&[
                Filter::Subtype(Subtype::Swamp),
                Filter::Subtype(Subtype::Forest),
            ]),
        )),
        Ability::tap_for_mana(ManaSet {
            colors: 0b01_0100,
            amount: 1,
        }),
    ])
    .card();

// Generated from the card store by `just card header`: notes go below the end marker.
//! Hinterland Harbor
//! Land
//!
//! This land enters tapped unless you control a Forest or an Island.
//! {T}: Add {G} or {U}.
// End of the generated card header.
// Provisional (unread 8cff01cb72bc, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HinterlandHarbor
    .abilities(&[
        Ability::replacing(&Replacement::enters_tapped_unless_you_control(
            1,
            &Filter::AnyOf(&[
                Filter::Subtype(Subtype::Forest),
                Filter::Subtype(Subtype::Island),
            ]),
        )),
        Ability::tap_for_mana(ManaSet {
            colors: 0b01_0010,
            amount: 1,
        }),
    ])
    .card();

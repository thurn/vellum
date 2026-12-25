// Generated from the card store by `just card header`: notes go below the end marker.
//! Isolated Chapel
//! Land
//!
//! This land enters tapped unless you control a Plains or a Swamp.
//! {T}: Add {W} or {B}.
// End of the generated card header.
// Provisional (unread 0478a9cf9c4b, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IsolatedChapel
    .abilities(&[
        Ability::replacing(&Replacement::enters_tapped_unless_you_control(
            1,
            &Filter::AnyOf(&[
                Filter::Subtype(Subtype::Plains),
                Filter::Subtype(Subtype::Swamp),
            ]),
        )),
        Ability::tap_for_mana(ManaSet {
            colors: 0b00_0101,
            amount: 1,
        }),
    ])
    .card();

// Generated from the card store by `just card header`: notes go below the end marker.
//! Sunpetal Grove
//! Land
//!
//! This land enters tapped unless you control a Forest or a Plains.
//! {T}: Add {G} or {W}.
// End of the generated card header.
// Provisional (unread e49fa46db2f7, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SunpetalGrove
    .abilities(&[
        Ability::replacing(&Replacement::enters_tapped_unless_you_control(
            1,
            &Filter::AnyOf(&[
                Filter::Subtype(Subtype::Forest),
                Filter::Subtype(Subtype::Plains),
            ]),
        )),
        Ability::tap_for_mana(ManaSet {
            colors: 0b01_0001,
            amount: 1,
        }),
    ])
    .card();

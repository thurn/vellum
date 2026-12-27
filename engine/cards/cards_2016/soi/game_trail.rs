// Generated from the card store by `just card header`: notes go below the end marker.
//! Game Trail
//! Land
//!
//! As this land enters, you may reveal a Mountain or Forest card from your hand. If you don't, this
//! land enters tapped.
//! {T}: Add {R} or {G}.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const REVEALED: Filter = Filter::AnyOf(&[
    Filter::Subtype(Subtype::Mountain),
    Filter::Subtype(Subtype::Forest),
]);

pub static CARD: CardDef = Printed::GameTrail
    .abilities(&[
        Ability::replacing(&Replacement::enters_tapped_unless_reveal(&REVEALED)),
        Ability::tap_for_mana(ManaSet {
            colors: 0b01_1000,
            amount: 1,
        }),
    ])
    .card();

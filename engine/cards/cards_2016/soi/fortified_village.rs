// Generated from the card store by `just card header`: notes go below the end marker.
//! Fortified Village
//! Land
//!
//! As this land enters, you may reveal a Forest or Plains card from your hand. If you don't, this
//! land enters tapped.
//! {T}: Add {G} or {W}.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const REVEALED: Filter = Filter::AnyOf(&[
    Filter::Subtype(Subtype::Forest),
    Filter::Subtype(Subtype::Plains),
]);

pub static CARD: CardDef = Printed::FortifiedVillage
    .abilities(&[
        Ability::replacing(&Replacement::enters_tapped_unless_reveal(&REVEALED)),
        Ability::tap_for_mana(ManaSet {
            colors: 0b01_0001,
            amount: 1,
        }),
    ])
    .card();

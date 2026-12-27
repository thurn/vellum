// Generated from the card store by `just card header`: notes go below the end marker.
//! Foreboding Ruins
//! Land
//!
//! As this land enters, you may reveal a Swamp or Mountain card from your hand. If you don't, this
//! land enters tapped.
//! {T}: Add {B} or {R}.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const REVEALED: Filter = Filter::AnyOf(&[
    Filter::Subtype(Subtype::Swamp),
    Filter::Subtype(Subtype::Mountain),
]);

pub static CARD: CardDef = Printed::ForebodingRuins
    .abilities(&[
        Ability::replacing(&Replacement::enters_tapped_unless_reveal(&REVEALED)),
        Ability::tap_for_mana(ManaSet {
            colors: 0b00_1100,
            amount: 1,
        }),
    ])
    .card();

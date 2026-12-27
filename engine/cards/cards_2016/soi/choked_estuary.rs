// Generated from the card store by `just card header`: notes go below the end marker.
//! Choked Estuary
//! Land
//!
//! As this land enters, you may reveal an Island or Swamp card from your hand. If you don't, this
//! land enters tapped.
//! {T}: Add {U} or {B}.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const REVEALED: Filter = Filter::AnyOf(&[
    Filter::Subtype(Subtype::Island),
    Filter::Subtype(Subtype::Swamp),
]);

pub static CARD: CardDef = Printed::ChokedEstuary
    .abilities(&[
        Ability::replacing(&Replacement::enters_tapped_unless_reveal(&REVEALED)),
        Ability::tap_for_mana(ManaSet {
            colors: 0b00_0110,
            amount: 1,
        }),
    ])
    .card();

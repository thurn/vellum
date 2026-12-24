// Generated from the card store by `just card header`: notes go below the end marker.
//! Obelisk of Grixis {3}
//! Artifact
//!
//! {T}: Add {U}, {B}, or {R}.
// End of the generated card header.
// Provisional (unread bba37cbff380, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ObeliskOfGrixis
    .abilities(&[Ability::tap_for_mana(ManaSet {
        colors: 0b00_1110,
        amount: 1,
    })])
    .card();

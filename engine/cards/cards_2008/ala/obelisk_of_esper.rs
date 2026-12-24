// Generated from the card store by `just card header`: notes go below the end marker.
//! Obelisk of Esper {3}
//! Artifact
//!
//! {T}: Add {W}, {U}, or {B}.
// End of the generated card header.
// Provisional (unread 1878d5443106, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ObeliskOfEsper
    .abilities(&[Ability::tap_for_mana(ManaSet {
        colors: 0b00_0111,
        amount: 1,
    })])
    .card();

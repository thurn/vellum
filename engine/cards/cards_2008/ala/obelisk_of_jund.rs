// Generated from the card store by `just card header`: notes go below the end marker.
//! Obelisk of Jund {3}
//! Artifact
//!
//! {T}: Add {B}, {R}, or {G}.
// End of the generated card header.
// Provisional (unread 4b8d3153f470, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ObeliskOfJund
    .abilities(&[Ability::tap_for_mana(ManaSet {
        colors: 0b01_1100,
        amount: 1,
    })])
    .card();

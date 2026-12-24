// Generated from the card store by `just card header`: notes go below the end marker.
//! Woodland Stream
//! Land
//!
//! This land enters tapped.
//! {T}: Add {G} or {U}.
// End of the generated card header.
// Provisional (unread cf260dc16359, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WoodlandStream
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet {
            colors: 0b01_0010,
            amount: 1,
        }),
    ])
    .card();

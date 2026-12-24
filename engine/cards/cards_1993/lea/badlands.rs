// Generated from the card store by `just card header`: notes go below the end marker.
//! Badlands
//! Land — Swamp Mountain
//!
//! ({T}: Add {B} or {R}.)
// End of the generated card header.
// Provisional (unread d40ce88be8d3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Badlands
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Black)),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Red)),
    ])
    .card();

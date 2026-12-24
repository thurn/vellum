// Generated from the card store by `just card header`: notes go below the end marker.
//! Geothermal Bog
//! Land — Swamp Mountain
//!
//! ({T}: Add {B} or {R}.)
//! This land enters tapped.
// End of the generated card header.
// Provisional (unread 42b8072c378e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GeothermalBog
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Black)),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Red)),
        Ability::replacing(&Replacement::ENTERS_TAPPED),
    ])
    .card();

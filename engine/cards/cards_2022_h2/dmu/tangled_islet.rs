// Generated from the card store by `just card header`: notes go below the end marker.
//! Tangled Islet
//! Land — Forest Island
//!
//! ({T}: Add {G} or {U}.)
//! This land enters tapped.
// End of the generated card header.
// Provisional (unread b687ac635113, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TangledIslet
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Blue)),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Green)),
        Ability::replacing(&Replacement::ENTERS_TAPPED),
    ])
    .card();

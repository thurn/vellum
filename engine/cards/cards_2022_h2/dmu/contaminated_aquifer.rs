// Generated from the card store by `just card header`: notes go below the end marker.
//! Contaminated Aquifer
//! Land — Island Swamp
//!
//! ({T}: Add {U} or {B}.)
//! This land enters tapped.
// End of the generated card header.
// Provisional (unread 9b24ebab5576, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ContaminatedAquifer
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Blue)),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Black)),
        Ability::replacing(&Replacement::ENTERS_TAPPED),
    ])
    .card();

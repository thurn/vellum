// Generated from the card store by `just card header`: notes go below the end marker.
//! Molten Tributary
//! Land — Island Mountain
//!
//! ({T}: Add {U} or {R}.)
//! This land enters tapped.
// End of the generated card header.
// Provisional (unread e56a5ff04bfd, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MoltenTributary
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Blue)),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Red)),
        Ability::replacing(&Replacement::ENTERS_TAPPED),
    ])
    .card();

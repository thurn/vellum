// Generated from the card store by `just card header`: notes go below the end marker.
//! Sacred Peaks
//! Land — Mountain Plains
//!
//! ({T}: Add {R} or {W}.)
//! This land enters tapped.
// End of the generated card header.
// Provisional (unread 33a9df2a24a8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SacredPeaks
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::White)),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Red)),
        Ability::replacing(&Replacement::ENTERS_TAPPED),
    ])
    .card();

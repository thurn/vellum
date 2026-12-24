// Generated from the card store by `just card header`: notes go below the end marker.
//! Marble Diamond {2}
//! Artifact
//!
//! This artifact enters tapped.
//! {T}: Add {W}.
// End of the generated card header.
// Provisional (unread 67fbc4c39cef, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MarbleDiamond
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet::one(ManaColor::White)),
    ])
    .card();

// Generated from the card store by `just card header`: notes go below the end marker.
//! Moss Diamond {2}
//! Artifact
//!
//! This artifact enters tapped.
//! {T}: Add {G}.
// End of the generated card header.
// Provisional (unread 2992b0564da7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MossDiamond
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Green)),
    ])
    .card();

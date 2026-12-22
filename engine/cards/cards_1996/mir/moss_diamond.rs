// Generated from the card store by `just card header`: notes go below the end marker.
//! Moss Diamond {2}
//! Artifact
//!
//! This artifact enters tapped.
//! {T}: Add {G}.
// End of the generated card header.
// Phase draft 2992b0564da7: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MossDiamond
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Green)),
    ])
    .card();

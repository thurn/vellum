// Generated from the card store by `just card header`: notes go below the end marker.
//! Charcoal Diamond {2}
//! Artifact
//!
//! This artifact enters tapped.
//! {T}: Add {B}.
// End of the generated card header.
// Phase draft 0a972810d293: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CharcoalDiamond
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Black)),
    ])
    .card();

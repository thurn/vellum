// Generated from the card store by `just card header`: notes go below the end marker.
//! Darkbore Pathway
//! Land
//!
//! {T}: Add {B}.
//!
//! Slitherbore Pathway
//! Land
//!
//! {T}: Add {G}.
// End of the generated card header.
// Phase draft 240226d8b1ea: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::DarkborePathway,
    PrintedShape::DarkborePathway,
    &[
        Printed::DarkborePathway
            .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Black))]),
        Printed::SlitherborePathway
            .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Green))]),
    ],
);

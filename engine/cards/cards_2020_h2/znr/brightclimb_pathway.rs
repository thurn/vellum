// Generated from the card store by `just card header`: notes go below the end marker.
//! Brightclimb Pathway
//! Land
//!
//! {T}: Add {W}.
//!
//! Grimclimb Pathway
//! Land
//!
//! {T}: Add {B}.
// End of the generated card header.
// Phase draft bf6d9aca4a6a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::BrightclimbPathway,
    PrintedShape::BrightclimbPathway,
    &[
        Printed::BrightclimbPathway
            .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::White))]),
        Printed::GrimclimbPathway
            .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Black))]),
    ],
);

// Generated from the card store by `just card header`: notes go below the end marker.
//! Hengegate Pathway
//! Land
//!
//! {T}: Add {W}.
//!
//! Mistgate Pathway
//! Land
//!
//! {T}: Add {U}.
// End of the generated card header.
// Phase draft b4f80aaa270e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::HengegatePathway,
    PrintedShape::HengegatePathway,
    &[
        Printed::HengegatePathway
            .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::White))]),
        Printed::MistgatePathway.abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Blue))]),
    ],
);

// Generated from the card store by `just card header`: notes go below the end marker.
//! Branchloft Pathway
//! Land
//!
//! {T}: Add {G}.
//!
//! Boulderloft Pathway
//! Land
//!
//! {T}: Add {W}.
// End of the generated card header.
// Phase draft 0ed4e6c82215: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::BranchloftPathway,
    PrintedShape::BranchloftPathway,
    &[
        Printed::BranchloftPathway
            .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Green))]),
        Printed::BoulderloftPathway
            .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::White))]),
    ],
);

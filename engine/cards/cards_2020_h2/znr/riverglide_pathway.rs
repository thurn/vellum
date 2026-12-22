// Generated from the card store by `just card header`: notes go below the end marker.
//! Riverglide Pathway
//! Land
//!
//! {T}: Add {U}.
//!
//! Lavaglide Pathway
//! Land
//!
//! {T}: Add {R}.
// End of the generated card header.
// Phase draft 7a2bee7b1501: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::RiverglidePathway,
    PrintedShape::RiverglidePathway,
    &[
        Printed::RiverglidePathway
            .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Blue))]),
        Printed::LavaglidePathway.abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Red))]),
    ],
);

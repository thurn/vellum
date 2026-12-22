// Generated from the card store by `just card header`: notes go below the end marker.
//! Clearwater Pathway
//! Land
//!
//! {T}: Add {U}.
//!
//! Murkwater Pathway
//! Land
//!
//! {T}: Add {B}.
// End of the generated card header.
// Phase draft 5525ac3dc61b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::ClearwaterPathway,
    PrintedShape::ClearwaterPathway,
    &[
        Printed::ClearwaterPathway
            .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Blue))]),
        Printed::MurkwaterPathway
            .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Black))]),
    ],
);

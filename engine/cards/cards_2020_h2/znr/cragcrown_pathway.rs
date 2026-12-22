// Generated from the card store by `just card header`: notes go below the end marker.
//! Cragcrown Pathway
//! Land
//!
//! {T}: Add {R}.
//!
//! Timbercrown Pathway
//! Land
//!
//! {T}: Add {G}.
// End of the generated card header.
// Phase draft 9a3a2af4fff7: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::CragcrownPathway,
    PrintedShape::CragcrownPathway,
    &[
        Printed::CragcrownPathway.abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Red))]),
        Printed::TimbercrownPathway
            .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Green))]),
    ],
);

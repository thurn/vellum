// Generated from the card store by `just card header`: notes go below the end marker.
//! Needleverge Pathway
//! Land
//!
//! {T}: Add {R}.
//!
//! Pillarverge Pathway
//! Land
//!
//! {T}: Add {W}.
// End of the generated card header.
// Phase draft 6a1633279175: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::NeedlevergePathway,
    PrintedShape::NeedlevergePathway,
    &[
        Printed::NeedlevergePathway
            .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Red))]),
        Printed::PillarvergePathway
            .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::White))]),
    ],
);

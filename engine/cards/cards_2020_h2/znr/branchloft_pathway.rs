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
// Provisional (unread 0ed4e6c82215, rulings, ui): `just set debt` says what is left to settle.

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

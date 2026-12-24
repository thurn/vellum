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
// Provisional (unread bf6d9aca4a6a, rulings, ui): `just set debt` says what is left to settle.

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

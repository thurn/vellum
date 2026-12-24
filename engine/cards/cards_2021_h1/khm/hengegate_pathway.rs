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
// Provisional (unread b4f80aaa270e, rulings, ui): `just set debt` says what is left to settle.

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

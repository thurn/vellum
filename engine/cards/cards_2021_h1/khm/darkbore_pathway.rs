// Generated from the card store by `just card header`: notes go below the end marker.
//! Darkbore Pathway
//! Land
//!
//! {T}: Add {B}.
//!
//! Slitherbore Pathway
//! Land
//!
//! {T}: Add {G}.
// End of the generated card header.
// Provisional (unread 240226d8b1ea, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::DarkborePathway,
    PrintedShape::DarkborePathway,
    &[
        Printed::DarkborePathway
            .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Black))]),
        Printed::SlitherborePathway
            .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Green))]),
    ],
);

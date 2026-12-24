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
// Provisional (unread 5525ac3dc61b, rulings, ui): `just set debt` says what is left to settle.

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

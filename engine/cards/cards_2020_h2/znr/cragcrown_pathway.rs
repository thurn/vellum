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
// Provisional (unread 9a3a2af4fff7, rulings, ui): `just set debt` says what is left to settle.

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

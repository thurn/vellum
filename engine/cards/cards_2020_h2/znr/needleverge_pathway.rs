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
// Provisional (unread 6a1633279175, rulings, ui): `just set debt` says what is left to settle.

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

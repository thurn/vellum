// Generated from the card store by `just card header`: notes go below the end marker.
//! Submerged Boneyard
//! Land
//!
//! This land enters tapped.
//! {T}: Add {U} or {B}.
// End of the generated card header.
// Provisional (unread 98ca258a05ed, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SubmergedBoneyard
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet {
            colors: 0b00_0110,
            amount: 1,
        }),
    ])
    .card();

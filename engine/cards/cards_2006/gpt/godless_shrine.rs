// Generated from the card store by `just card header`: notes go below the end marker.
//! Godless Shrine
//! Land — Plains Swamp
//!
//! ({T}: Add {W} or {B}.)
//! As this land enters, you may pay 2 life. If you don't, it enters tapped.
// End of the generated card header.
// Provisional (rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GodlessShrine
    .abilities(&[
        Ability::replacing(&Replacement::enters_tapped_unless_pay_life(2)),
        Ability::tap_for_mana(ManaSet::one(ManaColor::White)),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Black)),
    ])
    .card();

// Generated from the card store by `just card header`: notes go below the end marker.
//! Blood Crypt
//! Land — Swamp Mountain
//!
//! ({T}: Add {B} or {R}.)
//! As this land enters, you may pay 2 life. If you don't, it enters tapped.
// End of the generated card header.
// Provisional (unread 79cbb938e17c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BloodCrypt
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Black)),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Red)),
        Ability::replacing(&Replacement::enters_tapped_unless_pay_life(2)),
    ])
    .card();

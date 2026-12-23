// Generated from the card store by `just card header`: notes go below the end marker.
//! Sacred Foundry
//! Land — Mountain Plains
//!
//! ({T}: Add {R} or {W}.)
//! As this land enters, you may pay 2 life. If you don't, it enters tapped.
// End of the generated card header.
// Provisional (rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SacredFoundry
    .abilities(&[
        Ability::replacing(&Replacement::enters_tapped_unless_pay_life(2)),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Red)),
        Ability::tap_for_mana(ManaSet::one(ManaColor::White)),
    ])
    .card();

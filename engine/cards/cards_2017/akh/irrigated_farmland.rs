// Generated from the card store by `just card header`: notes go below the end marker.
//! Irrigated Farmland
//! Land — Plains Island
//!
//! ({T}: Add {W} or {U}.)
//! This land enters tapped.
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (unread 3f8e19e24e02, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IrrigatedFarmland
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::White)),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Blue)),
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::cycling(mana("{2}")),
    ])
    .card();

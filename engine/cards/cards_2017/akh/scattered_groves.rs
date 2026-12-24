// Generated from the card store by `just card header`: notes go below the end marker.
//! Scattered Groves
//! Land — Forest Plains
//!
//! ({T}: Add {G} or {W}.)
//! This land enters tapped.
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (unread 18100e9fc756, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScatteredGroves
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::White)),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Green)),
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::cycling(mana("{2}")),
    ])
    .card();

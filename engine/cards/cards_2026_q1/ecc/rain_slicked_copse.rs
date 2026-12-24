// Generated from the card store by `just card header`: notes go below the end marker.
//! Rain-Slicked Copse
//! Land — Forest Island
//!
//! ({T}: Add {G} or {U}.)
//! This land enters tapped.
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (unread c037bfcefcc1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RainSlickedCopse
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Blue)),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Green)),
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::cycling(mana("{2}")),
    ])
    .card();

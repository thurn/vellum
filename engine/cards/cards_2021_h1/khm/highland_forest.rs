// Generated from the card store by `just card header`: notes go below the end marker.
//! Highland Forest
//! Snow Land — Mountain Forest
//!
//! ({T}: Add {R} or {G}.)
//! This land enters tapped.
// End of the generated card header.
// Provisional (unread c9f898631b96, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HighlandForest
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Red)),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Green)),
        Ability::replacing(&Replacement::ENTERS_TAPPED),
    ])
    .card();

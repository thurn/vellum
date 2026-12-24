// Generated from the card store by `just card header`: notes go below the end marker.
//! Snow-Covered Forest
//! Basic Snow Land — Forest
//!
//! ({T}: Add {G}.)
// End of the generated card header.
// Provisional (unread 260c264bd9d6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SnowCoveredForest
    .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Green))])
    .card();

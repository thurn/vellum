// Generated from the card store by `just card header`: notes go below the end marker.
//! Arctic Treeline
//! Snow Land — Forest Plains
//!
//! ({T}: Add {G} or {W}.)
//! This land enters tapped.
// End of the generated card header.
// Provisional (unread 346de666ad95, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArcticTreeline
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::White)),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Green)),
        Ability::replacing(&Replacement::ENTERS_TAPPED),
    ])
    .card();

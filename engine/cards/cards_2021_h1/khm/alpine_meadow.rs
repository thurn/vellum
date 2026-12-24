// Generated from the card store by `just card header`: notes go below the end marker.
//! Alpine Meadow
//! Snow Land — Mountain Plains
//!
//! ({T}: Add {R} or {W}.)
//! This land enters tapped.
// End of the generated card header.
// Phase draft dbc2f89e3976: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AlpineMeadow
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::White)),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Red)),
        Ability::replacing(&Replacement::ENTERS_TAPPED),
    ])
    .card();

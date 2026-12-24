// Generated from the card store by `just card header`: notes go below the end marker.
//! Alpine Meadow
//! Snow Land — Mountain Plains
//!
//! ({T}: Add {R} or {W}.)
//! This land enters tapped.
// End of the generated card header.
// Provisional (unread dbc2f89e3976, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AlpineMeadow
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::White)),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Red)),
        Ability::replacing(&Replacement::ENTERS_TAPPED),
    ])
    .card();

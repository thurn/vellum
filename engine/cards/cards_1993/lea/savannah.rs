// Generated from the card store by `just card header`: notes go below the end marker.
//! Savannah
//! Land — Forest Plains
//!
//! ({T}: Add {G} or {W}.)
// End of the generated card header.
// Provisional (unread 44a91a7ffc25, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Savannah
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::White)),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Green)),
    ])
    .card();

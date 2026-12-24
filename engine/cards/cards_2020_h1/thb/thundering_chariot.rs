// Generated from the card store by `just card header`: notes go below the end marker.
//! Thundering Chariot {4}
//! Artifact — Vehicle, 3/3
//!
//! First strike, trample, haste
//! Crew 1 (Tap any number of creatures you control with total power 1 or more: This Vehicle becomes
//! an artifact creature until end of turn.)
// End of the generated card header.
// Provisional (unread b214660f1696, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThunderingChariot
    .keywords(
        Keywords::FIRST_STRIKE
            .union(Keywords::HASTE)
            .union(Keywords::TRAMPLE),
    )
    .abilities(&[Ability::crew(1)])
    .card();

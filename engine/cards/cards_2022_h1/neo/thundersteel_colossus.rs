// Generated from the card store by `just card header`: notes go below the end marker.
//! Thundersteel Colossus {7}
//! Artifact — Vehicle, 7/7
//!
//! Trample, haste
//! Crew 2 (Tap any number of creatures you control with total power 2 or more: This Vehicle becomes
//! an artifact creature until end of turn.)
// End of the generated card header.
// Provisional (unread 8f07adec99df, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThundersteelColossus
    .keywords(Keywords::HASTE.union(Keywords::TRAMPLE))
    .abilities(&[Ability::crew(2)])
    .card();

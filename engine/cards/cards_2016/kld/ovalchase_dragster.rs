// Generated from the card store by `just card header`: notes go below the end marker.
//! Ovalchase Dragster {4}
//! Artifact — Vehicle, 6/1
//!
//! Trample, haste
//! Crew 1 (Tap any number of creatures you control with total power 1 or more: This Vehicle becomes
//! an artifact creature until end of turn.)
// End of the generated card header.
// Provisional (unread 10277c828a61, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OvalchaseDragster
    .keywords(Keywords::HASTE.union(Keywords::TRAMPLE))
    .abilities(&[Ability::crew(1)])
    .card();

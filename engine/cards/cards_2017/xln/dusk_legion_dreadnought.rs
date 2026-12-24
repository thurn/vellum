// Generated from the card store by `just card header`: notes go below the end marker.
//! Dusk Legion Dreadnought {5}
//! Artifact — Vehicle, 4/6
//!
//! Vigilance
//! Crew 2 (Tap any number of creatures you control with total power 2 or more: This Vehicle becomes
//! an artifact creature until end of turn.)
// End of the generated card header.
// Provisional (unread 3ed1b8f20f09, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DuskLegionDreadnought
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::crew(2)])
    .card();

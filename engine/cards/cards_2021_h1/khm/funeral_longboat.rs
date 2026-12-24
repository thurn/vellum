// Generated from the card store by `just card header`: notes go below the end marker.
//! Funeral Longboat {2}
//! Artifact — Vehicle, 3/3
//!
//! Vigilance
//! Crew 1 (Tap any number of creatures you control with total power 1 or more: This Vehicle becomes
//! an artifact creature until end of turn.)
// End of the generated card header.
// Provisional (unread 18e887ab28d7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FuneralLongboat
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::crew(1)])
    .card();

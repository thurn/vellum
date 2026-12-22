// Generated from the card store by `just card header`: notes go below the end marker.
//! Thundering Chariot {4}
//! Artifact — Vehicle, 3/3
//!
//! First strike, trample, haste
//! Crew 1 (Tap any number of creatures you control with total power 1 or more: This Vehicle becomes
//! an artifact creature until end of turn.)
// End of the generated card header.
// Phase draft b214660f1696: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThunderingChariot
    .keywords(
        Keywords::FIRST_STRIKE
            .union(Keywords::HASTE)
            .union(Keywords::TRAMPLE),
    )
    .abilities(&[Ability::crew(1)])
    .card();

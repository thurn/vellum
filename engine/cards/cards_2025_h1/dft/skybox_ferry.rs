// Generated from the card store by `just card header`: notes go below the end marker.
//! Skybox Ferry {5}
//! Artifact — Vehicle, 4/4
//!
//! Flying
//! Crew 2 (Tap any number of creatures you control with total power 2 or more: This Vehicle becomes
//! an artifact creature until end of turn.)
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Phase draft 238a7b1201f9: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkyboxFerry
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::crew(2), Ability::cycling(mana("{2}"))])
    .card();

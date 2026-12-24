// Generated from the card store by `just card header`: notes go below the end marker.
//! Skybox Ferry {5}
//! Artifact — Vehicle, 4/4
//!
//! Flying
//! Crew 2 (Tap any number of creatures you control with total power 2 or more: This Vehicle becomes
//! an artifact creature until end of turn.)
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (unread 238a7b1201f9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkyboxFerry
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::crew(2), Ability::cycling(mana("{2}"))])
    .card();

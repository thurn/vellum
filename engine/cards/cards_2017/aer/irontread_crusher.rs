// Generated from the card store by `just card header`: notes go below the end marker.
//! Irontread Crusher {4}
//! Artifact — Vehicle, 6/6
//!
//! Crew 3 (Tap any number of creatures you control with total power 3 or more: This Vehicle becomes
//! an artifact creature until end of turn.)
// End of the generated card header.
// Provisional (unread 8b5a86a08653, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IrontreadCrusher
    .abilities(&[Ability::crew(3)])
    .card();

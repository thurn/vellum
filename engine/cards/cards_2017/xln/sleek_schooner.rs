// Generated from the card store by `just card header`: notes go below the end marker.
//! Sleek Schooner {3}
//! Artifact — Vehicle, 4/3
//!
//! Crew 1 (Tap any number of creatures you control with total power 1 or more: This Vehicle becomes
//! an artifact creature until end of turn.)
// End of the generated card header.
// Provisional (unread 22dc37481422, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SleekSchooner.abilities(&[Ability::crew(1)]).card();

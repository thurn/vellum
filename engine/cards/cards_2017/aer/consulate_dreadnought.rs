// Generated from the card store by `just card header`: notes go below the end marker.
//! Consulate Dreadnought {1}
//! Artifact — Vehicle, 7/11
//!
//! Crew 6 (Tap any number of creatures you control with total power 6 or more: This Vehicle becomes
//! an artifact creature until end of turn.)
// End of the generated card header.
// Provisional (unread 9585e38076da, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ConsulateDreadnought
    .abilities(&[Ability::crew(6)])
    .card();

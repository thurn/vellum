// Generated from the card store by `just card header`: notes go below the end marker.
//! Piranha Fly {1}{U}
//! Creature — Fish Insect, 2/1
//!
//! Flying
//! This creature enters tapped.
// End of the generated card header.
// Provisional (unread 57d55bba681f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PiranhaFly
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::replacing(&Replacement::ENTERS_TAPPED)])
    .card();

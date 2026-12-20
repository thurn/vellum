// Generated from the card store by `just card header`: notes go below the end marker.
//! Piranha Fly {1}{U}
//! Creature — Fish Insect, 2/1
//!
//! Flying
//! This creature enters tapped.
// End of the generated card header.
// Phase draft 57d55bba681f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PiranhaFly
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::replacing(&Replacement::ENTERS_TAPPED)])
    .card();

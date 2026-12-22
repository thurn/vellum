// Generated from the card store by `just card header`: notes go below the end marker.
//! Horrible Hordes {3}
//! Artifact Creature — Spirit, 2/2
//!
//! Rampage 1 (Whenever this creature becomes blocked, it gets +1/+1 until end of turn for each
//! creature blocking it beyond the first.)
// End of the generated card header.
// Phase draft 47b1c30571c9: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HorribleHordes
    .abilities(&[Ability::rampage(1)])
    .card();

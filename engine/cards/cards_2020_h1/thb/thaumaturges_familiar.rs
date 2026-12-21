// Generated from the card store by `just card header`: notes go below the end marker.
//! Thaumaturge's Familiar {3}
//! Artifact Creature — Bird, 1/3
//!
//! Flying
//! When this creature enters, scry 1.
// End of the generated card header.
// Phase draft 6f858e6eb207: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThaumaturgesFamiliar
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&scry(you(), 1))])
    .card();

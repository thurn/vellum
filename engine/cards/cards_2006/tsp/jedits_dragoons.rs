// Generated from the card store by `just card header`: notes go below the end marker.
//! Jedit's Dragoons {5}{W}
//! Creature — Cat Soldier, 2/5
//!
//! Vigilance
//! When this creature enters, you gain 4 life.
// End of the generated card header.
// Phase draft 00c165951571: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JeditsDragoons
    .keywords(Keywords::VIGILANCE)
    .abilities(&[when_enters(&gain_life(you(), 4))])
    .card();

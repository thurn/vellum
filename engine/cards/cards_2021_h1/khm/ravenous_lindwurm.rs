// Generated from the card store by `just card header`: notes go below the end marker.
//! Ravenous Lindwurm {4}{G}{G}
//! Creature — Wurm, 6/6
//!
//! When this creature enters, you gain 4 life.
// End of the generated card header.
// Phase draft ac8bc11e0809: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RavenousLindwurm
    .abilities(&[when_enters(&gain_life(you(), 4))])
    .card();

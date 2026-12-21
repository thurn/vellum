// Generated from the card store by `just card header`: notes go below the end marker.
//! Wrecking Beast {5}{G}{G}
//! Creature — Beast, 6/6
//!
//! Riot (This creature enters with your choice of a +1/+1 counter or haste.)
//! Trample
// End of the generated card header.
// Phase draft c6a688e93a29: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WreckingBeast
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::riot()])
    .card();

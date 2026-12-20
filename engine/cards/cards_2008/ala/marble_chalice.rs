// Generated from the card store by `just card header`: notes go below the end marker.
//! Marble Chalice {2}{W}
//! Artifact
//!
//! {T}: You gain 1 life.
// End of the generated card header.
// Phase draft c7dc98324663: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MarbleChalice
    .abilities(&[Ability::activated(Cost::TAP).effect(&gain_life(you(), 1))])
    .card();

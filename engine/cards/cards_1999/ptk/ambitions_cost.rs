// Generated from the card store by `just card header`: notes go below the end marker.
//! Ambition's Cost {3}{B}
//! Sorcery
//!
//! You draw three cards and lose 3 life.
// End of the generated card header.
// Phase draft 4b83ad27129c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AmbitionsCost
    .abilities(&[Ability::spell().effect(&sequence(&[draw(you(), 3), lose_life(you(), 3)]))])
    .card();

// Generated from the card store by `just card header`: notes go below the end marker.
//! Harmonize {2}{G}{G}
//! Sorcery
//!
//! Draw three cards.
// End of the generated card header.
// Phase draft 42e1007093f1: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Harmonize
    .abilities(&[Ability::spell().effect(&draw(you(), 3))])
    .card();

// Generated from the card store by `just card header`: notes go below the end marker.
//! Ghoulcaller's Bell {1}
//! Artifact
//!
//! {T}: Each player mills a card.
// End of the generated card header.
// Phase draft dc733204e8c6: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GhoulcallersBell
    .abilities(&[Ability::activated(Cost::TAP).effect(&mill(each_player(), 1))])
    .card();

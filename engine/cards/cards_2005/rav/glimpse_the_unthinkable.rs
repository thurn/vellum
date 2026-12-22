// Generated from the card store by `just card header`: notes go below the end marker.
//! Glimpse the Unthinkable {U}{B}
//! Sorcery
//!
//! Target player mills ten cards.
// End of the generated card header.
// Phase draft 6efb8266f5b3: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GlimpseTheUnthinkable
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&mill(target_player(), 10))])
    .card();

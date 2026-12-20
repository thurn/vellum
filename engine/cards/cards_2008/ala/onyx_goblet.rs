// Generated from the card store by `just card header`: notes go below the end marker.
//! Onyx Goblet {2}{B}
//! Artifact
//!
//! {T}: Target player loses 1 life.
// End of the generated card header.
// Phase draft 567582e72e96: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OnyxGoblet
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::player())
        .effect(&lose_life(target_player(), 1))])
    .card();

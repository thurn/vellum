// Generated from the card store by `just card header`: notes go below the end marker.
//! Squee's Toy {1}
//! Artifact
//!
//! {T}: Prevent the next 1 damage that would be dealt to target creature this turn.
// End of the generated card header.
// Phase draft 21ec518ac398: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SqueesToy
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::creature())
        .effect(&prevent_next_damage(Recipients::Permanents(target()), 1))])
    .card();

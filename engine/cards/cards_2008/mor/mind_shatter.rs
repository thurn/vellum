// Generated from the card store by `just card header`: notes go below the end marker.
//! Mind Shatter {X}{B}{B}
//! Sorcery
//!
//! Target player discards X cards at random.
// End of the generated card header.
// Phase draft 11a76597e76e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MindShatter
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&discard_at_random(target_player(), Amount::X))])
    .card();

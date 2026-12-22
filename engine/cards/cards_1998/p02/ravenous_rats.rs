// Generated from the card store by `just card header`: notes go below the end marker.
//! Ravenous Rats {1}{B}
//! Creature — Rat, 1/1
//!
//! When this creature enters, target opponent discards a card.
// End of the generated card header.
// Phase draft 60b7cfb9ffd1: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RavenousRats
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::opponent())
        .effect(&discard(target_player(), 1))])
    .card();

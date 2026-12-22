// Generated from the card store by `just card header`: notes go below the end marker.
//! Tormod's Cryptkeeper {3}
//! Artifact Creature — Golem, 3/2
//!
//! Vigilance
//! {T}, Sacrifice this creature: Exile target player's graveyard.
// End of the generated card header.
// Phase draft f210293c6fba: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TormodsCryptkeeper
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::activated(tap_and_sacrifice())
        .target(&TargetSpec::player())
        .effect(&exile(graveyard_of(&target_player())))])
    .card();

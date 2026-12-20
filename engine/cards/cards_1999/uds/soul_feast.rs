// Generated from the card store by `just card header`: notes go below the end marker.
//! Soul Feast {3}{B}{B}
//! Sorcery
//!
//! Target player loses 4 life and you gain 4 life.
// End of the generated card header.
// Phase draft 2951e6273cf3: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SoulFeast
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            lose_life(target_player(), 4),
            gain_life(you(), 4),
        ]))])
    .card();

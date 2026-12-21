// Generated from the card store by `just card header`: notes go below the end marker.
//! Sovereign's Bite {1}{B}
//! Sorcery
//!
//! Target player loses 3 life and you gain 3 life.
// End of the generated card header.
// Phase draft c060a1767763: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SovereignsBite
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            lose_life(target_player(), 3),
            gain_life(you(), 3),
        ]))])
    .card();

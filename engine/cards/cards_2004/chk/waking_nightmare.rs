// Generated from the card store by `just card header`: notes go below the end marker.
//! Waking Nightmare {2}{B}
//! Sorcery — Arcane
//!
//! Target player discards two cards.
// End of the generated card header.
// Phase draft 9abdc88a1950: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WakingNightmare
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&discard(target_player(), 2))])
    .card();

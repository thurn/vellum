// Generated from the card store by `just card header`: notes go below the end marker.
//! Rottenheart Ghoul {3}{B}
//! Creature — Zombie, 2/4
//!
//! When this creature dies, target player discards a card.
// End of the generated card header.
// Phase draft 64dc4652a3eb: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RottenheartGhoul
    .abilities(&[Ability::triggered(&Trigger::DIES)
        .target(&TargetSpec::player())
        .effect(&discard(target_player(), 1))])
    .card();

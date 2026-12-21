// Generated from the card store by `just card header`: notes go below the end marker.
//! Watcher of the Wayside {3}
//! Artifact Creature — Golem, 3/2
//!
//! When this creature enters, target player mills two cards. You gain 2 life. (To mill two cards, a
//! player puts the top two cards of their library into their graveyard.)
// End of the generated card header.
// Phase draft 61f4b2a7b32b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WatcherOfTheWayside
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::player())
        .effect(&sequence(&[mill(target_player(), 2), gain_life(you(), 2)]))])
    .card();

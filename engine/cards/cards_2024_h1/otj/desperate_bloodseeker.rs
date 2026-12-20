// Generated from the card store by `just card header`: notes go below the end marker.
//! Desperate Bloodseeker {1}{B}
//! Creature — Vampire, 2/2
//!
//! Lifelink
//! When this creature enters, target player mills two cards. (They put the top two cards of their
//! library into their graveyard.)
// End of the generated card header.
// Phase draft c3a5efd0191a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DesperateBloodseeker
    .keywords(Keywords::LIFELINK)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::player())
        .effect(&mill(target_player(), 2))])
    .card();

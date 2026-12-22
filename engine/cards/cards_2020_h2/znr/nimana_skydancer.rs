// Generated from the card store by `just card header`: notes go below the end marker.
//! Nimana Skydancer {2}{B}
//! Creature — Human Rogue, 2/1
//!
//! Flash
//! Flying
//! When this creature enters, target opponent mills two cards. (They put the top two cards of their
//! library into their graveyard.)
// End of the generated card header.
// Phase draft bbbd749b49cf: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NimanaSkydancer
    .keywords(Keywords::FLASH.union(Keywords::FLYING))
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::opponent())
        .effect(&mill(target_player(), 2))])
    .card();

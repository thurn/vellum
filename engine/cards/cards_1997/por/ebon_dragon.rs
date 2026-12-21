// Generated from the card store by `just card header`: notes go below the end marker.
//! Ebon Dragon {5}{B}{B}
//! Creature — Dragon, 5/4
//!
//! Flying
//! When this creature enters, you may have target opponent discard a card.
// End of the generated card header.
// Phase draft 1fd80b44b014: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EbonDragon
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::opponent())
        .effect(&may(you(), &discard(target_player(), 1)))])
    .card();

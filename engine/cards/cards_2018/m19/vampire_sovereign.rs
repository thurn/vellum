// Generated from the card store by `just card header`: notes go below the end marker.
//! Vampire Sovereign {3}{B}{B}
//! Creature — Vampire Noble, 3/4
//!
//! Flying
//! When this creature enters, target opponent loses 3 life and you gain 3 life.
// End of the generated card header.
// Phase draft 1bfb2e811af7: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VampireSovereign
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            lose_life(target_player(), 3),
            gain_life(you(), 3),
        ]))])
    .card();

// Generated from the card store by `just card header`: notes go below the end marker.
//! Skymarch Bloodletter {2}{B}
//! Creature — Vampire Soldier, 2/2
//!
//! Flying
//! When this creature enters, target opponent loses 1 life and you gain 1 life.
// End of the generated card header.
// Phase draft de9d005d0c2f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkymarchBloodletter
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            lose_life(target_player(), 1),
            gain_life(you(), 1),
        ]))])
    .card();

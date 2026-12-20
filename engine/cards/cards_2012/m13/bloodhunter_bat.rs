// Generated from the card store by `just card header`: notes go below the end marker.
//! Bloodhunter Bat {3}{B}
//! Creature — Bat, 2/2
//!
//! Flying
//! When this creature enters, target player loses 2 life and you gain 2 life.
// End of the generated card header.
// Phase draft 536ba23ade89: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BloodhunterBat
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            lose_life(target_player(), 2),
            gain_life(you(), 2),
        ]))])
    .card();

// Generated from the card store by `just card header`: notes go below the end marker.
//! Dakmor Ghoul {2}{B}{B}
//! Creature — Zombie, 2/2
//!
//! When this creature enters, target opponent loses 2 life and you gain 2 life.
// End of the generated card header.
// Phase draft b75ec5acd64a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DakmorGhoul
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            lose_life(target_player(), 2),
            gain_life(you(), 2),
        ]))])
    .card();

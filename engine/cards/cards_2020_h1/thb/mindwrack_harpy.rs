// Generated from the card store by `just card header`: notes go below the end marker.
//! Mindwrack Harpy {3}{B}
//! Enchantment Creature — Harpy, 3/2
//!
//! Flying
//! At the beginning of combat on your turn, each player mills three cards.
// End of the generated card header.
// Phase draft 841ff81cafc7: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MindwrackHarpy
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .effect(&mill(each_player(), 3)),
    ])
    .card();

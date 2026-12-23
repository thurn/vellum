// Generated from the card store by `just card header`: notes go below the end marker.
//! Tether Technician {4}{R}
//! Creature — Minotaur Artificer, 4/5
//!
//! Reach
//! When this creature enters, you may discard a card. When you do, this creature deals 2 damage to
//! any target.
// End of the generated card header.
// Phase draft 4858589f7ef8: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TetherTechnician
    .keywords(Keywords::REACH)
    .abilities(&[
        when_enters(&sequence(&[
            may(you(), &discard(you(), 1)),
            reflexive(Condition::Did, 1),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(2)),
    ])
    .card();

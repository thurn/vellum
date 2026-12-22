// Generated from the card store by `just card header`: notes go below the end marker.
//! Viashino Pyromancer {1}{R}
//! Creature — Lizard Wizard, 2/1
//!
//! When this creature enters, it deals 2 damage to target player or planeswalker.
// End of the generated card header.
// Phase draft c958d6ac9807: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ViashinoPyromancer
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::PermanentOrPlayer,
            Filter::Types(Types::PLANESWALKER),
        ))
        .effect(&deal_damage_to_any_target(2))])
    .card();

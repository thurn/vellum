// Generated from the card store by `just card header`: notes go below the end marker.
//! Goretusk Firebeast {5}{R}
//! Creature — Elemental Boar Beast, 2/2
//!
//! When this creature enters, it deals 4 damage to target player or planeswalker.
// End of the generated card header.
// Phase draft c1e977d6a70c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoretuskFirebeast
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::PermanentOrPlayer,
            Filter::Types(Types::PLANESWALKER),
        ))
        .effect(&deal_damage_to_any_target(4))])
    .card();

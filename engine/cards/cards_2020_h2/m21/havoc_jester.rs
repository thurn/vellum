// Generated from the card store by `just card header`: notes go below the end marker.
//! Havoc Jester {4}{R}
//! Creature — Devil, 5/5
//!
//! Whenever you sacrifice a permanent, this creature deals 1 damage to any target.
// End of the generated card header.
// Phase draft faf07b528600: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HavocJester
    .abilities(&[Ability::triggered(
        &const { Trigger::sacrifices(Players::You, vellum_card::Subject::A(Filter::Any)) },
    )
    .target(&TargetSpec::any_target())
    .effect(&deal_damage_to_any_target(1))])
    .card();

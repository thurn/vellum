// Generated from the card store by `just card header`: notes go below the end marker.
//! Raging Regisaur {2}{R}{G}
//! Creature — Dinosaur, 4/4
//!
//! Whenever this creature attacks, it deals 1 damage to any target.
// End of the generated card header.
// Phase draft 1e2e2abb5959: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RagingRegisaur
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(1))])
    .card();

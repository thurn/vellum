// Generated from the card store by `just card header`: notes go below the end marker.
//! Myr Moonvessel {1}
//! Artifact Creature — Myr, 1/1
//!
//! When this creature dies, add {C}.
// End of the generated card header.
// Phase draft 81ed9e000a2a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MyrMoonvessel
    .abilities(
        &[Ability::triggered(&Trigger::DIES).effect(&add_mana_of_kind(
            you(),
            ManaColor::Colorless,
            Amount::Fixed(1),
        ))],
    )
    .card();

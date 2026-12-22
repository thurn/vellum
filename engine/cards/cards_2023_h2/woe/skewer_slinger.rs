// Generated from the card store by `just card header`: notes go below the end marker.
//! Skewer Slinger {1}{R}
//! Creature — Dwarf Knight, 1/3
//!
//! Reach
//! Whenever this creature blocks or becomes blocked by a creature, this creature deals 1 damage to
//! that creature.
// End of the generated card header.
// Phase draft b9e409d9d4a8: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkewerSlinger
    .keywords(Keywords::REACH)
    .abilities(&[Ability::triggered(
        &const { Trigger::blocks_or_becomes_blocked_by(&Filter::Types(Types::CREATURE)) },
    )
    .effect(&Effect::DealDamage {
        to: Recipients::Permanents(Objects::TriggeredOn),
        amount: Amount::Fixed(1),
    })])
    .card();

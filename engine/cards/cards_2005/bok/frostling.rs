// Generated from the card store by `just card header`: notes go below the end marker.
//! Frostling {R}
//! Creature — Spirit, 1/1
//!
//! Sacrifice this creature: It deals 1 damage to target creature.
// End of the generated card header.
// Phase draft 4581ee0e2476: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Frostling
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE]))
        .target(&TargetSpec::creature())
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Fixed(1),
        })])
    .card();

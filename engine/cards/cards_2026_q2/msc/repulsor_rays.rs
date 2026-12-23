// Generated from the card store by `just card header`: notes go below the end marker.
//! Repulsor Rays {R}
//! Sorcery
//!
//! Repulsor Rays deals 3 damage to target creature.
// End of the generated card header.
// Phase draft beed22412682: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RepulsorRays
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Fixed(3),
        })])
    .card();

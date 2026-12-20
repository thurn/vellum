// Generated from the card store by `just card header`: notes go below the end marker.
//! Flametongue Kavu {3}{R}
//! Creature — Kavu, 4/2
//!
//! When this creature enters, it deals 4 damage to target creature.
// End of the generated card header.
// Phase draft a772afd536a0: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FlametongueKavu
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::creature())
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Fixed(4),
        })])
    .card();

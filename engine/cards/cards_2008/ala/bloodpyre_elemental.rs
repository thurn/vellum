// Generated from the card store by `just card header`: notes go below the end marker.
//! Bloodpyre Elemental {4}{R}
//! Creature — Elemental, 4/1
//!
//! Sacrifice this creature: It deals 4 damage to target creature. Activate only as a sorcery.
// End of the generated card header.
// Phase draft 6e061e253d34: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BloodpyreElemental
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE]))
        .as_a_sorcery()
        .target(&TargetSpec::creature())
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Fixed(4),
        })])
    .card();

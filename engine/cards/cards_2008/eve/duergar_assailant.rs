// Generated from the card store by `just card header`: notes go below the end marker.
//! Duergar Assailant {R/W}
//! Creature — Dwarf Soldier, 1/1
//!
//! Sacrifice this creature: It deals 1 damage to target attacking or blocking creature.
// End of the generated card header.
// Phase draft 8376f91398de: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DuergarAssailant
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE]))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::AnyOf(&[Filter::Attacking, Filter::Blocking]),
            ]),
        ))
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Fixed(1),
        })])
    .card();

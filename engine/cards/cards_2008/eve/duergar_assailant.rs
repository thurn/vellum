// Generated from the card store by `just card header`: notes go below the end marker.
//! Duergar Assailant {R/W}
//! Creature — Dwarf Soldier, 1/1
//!
//! Sacrifice this creature: It deals 1 damage to target attacking or blocking creature.
// End of the generated card header.
// Provisional (unread 8376f91398de, rulings, ui): `just set debt` says what is left to settle.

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

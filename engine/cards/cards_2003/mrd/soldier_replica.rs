// Generated from the card store by `just card header`: notes go below the end marker.
//! Soldier Replica {3}
//! Artifact Creature — Soldier, 1/3
//!
//! {1}{W}, Sacrifice this creature: It deals 3 damage to target attacking or blocking creature.
// End of the generated card header.
// Provisional (unread 423b37af6c19, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SoldierReplica
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}{W}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::AnyOf(&[Filter::Attacking, Filter::Blocking]),
                ]),
            ))
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(3),
            }),
    ])
    .card();

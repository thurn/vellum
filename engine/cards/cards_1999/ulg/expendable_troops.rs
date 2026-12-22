// Generated from the card store by `just card header`: notes go below the end marker.
//! Expendable Troops {1}{W}
//! Creature — Human Soldier, 2/1
//!
//! {T}, Sacrifice this creature: It deals 2 damage to target attacking or blocking creature.
// End of the generated card header.
// Phase draft c50cafa25b77: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ExpendableTroops
    .abilities(&[Ability::activated(tap_and_sacrifice())
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::AnyOf(&[Filter::Attacking, Filter::Blocking]),
            ]),
        ))
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Fixed(2),
        })])
    .card();

// Generated from the card store by `just card header`: notes go below the end marker.
//! Dive Bomber {3}{W}
//! Creature — Bird Soldier, 2/2
//!
//! Flying
//! {T}, Sacrifice this creature: It deals 2 damage to target attacking or blocking creature.
// End of the generated card header.
// Phase draft 864ce3fa626b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DiveBomber
    .keywords(Keywords::FLYING)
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

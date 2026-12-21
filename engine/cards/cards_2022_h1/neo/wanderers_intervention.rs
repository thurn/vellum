// Generated from the card store by `just card header`: notes go below the end marker.
//! Wanderer's Intervention {1}{W}
//! Instant
//!
//! Wanderer's Intervention deals 4 damage to target attacking or blocking creature.
// End of the generated card header.
// Phase draft 25c39ae5161f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WanderersIntervention
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::AnyOf(&[Filter::Attacking, Filter::Blocking]),
            ]),
        ))
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Fixed(4),
        })])
    .card();

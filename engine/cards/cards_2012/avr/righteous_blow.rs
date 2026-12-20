// Generated from the card store by `just card header`: notes go below the end marker.
//! Righteous Blow {W}
//! Instant
//!
//! Righteous Blow deals 2 damage to target attacking or blocking creature.
// End of the generated card header.
// Phase draft 2ebc93566cea: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RighteousBlow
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
            amount: Amount::Fixed(2),
        })])
    .card();

// Generated from the card store by `just card header`: notes go below the end marker.
//! Hamato Ninpō {1}{W}
//! Instant
//!
//! Hamato Ninpō deals 4 damage to target attacking or blocking creature.
// End of the generated card header.
// Phase draft f8408d4a8f65: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HamatoNinpo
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

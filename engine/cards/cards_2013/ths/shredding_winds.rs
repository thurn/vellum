// Generated from the card store by `just card header`: notes go below the end marker.
//! Shredding Winds {2}{G}
//! Instant
//!
//! Shredding Winds deals 7 damage to target creature with flying.
// End of the generated card header.
// Phase draft 58617e939575: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShreddingWinds
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Keywords(Keywords::FLYING),
            ]),
        ))
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Fixed(7),
        })])
    .card();

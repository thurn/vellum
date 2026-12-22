// Generated from the card store by `just card header`: notes go below the end marker.
//! Leaf Arrow {G}
//! Instant
//!
//! Leaf Arrow deals 3 damage to target creature with flying.
// End of the generated card header.
// Phase draft aeb23b847396: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LeafArrow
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
            amount: Amount::Fixed(3),
        })])
    .card();

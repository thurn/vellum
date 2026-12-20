// Generated from the card store by `just card header`: notes go below the end marker.
//! Roast {1}{R}
//! Sorcery
//!
//! Roast deals 5 damage to target creature without flying.
// End of the generated card header.
// Phase draft 5e945f641f24: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Roast
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Keywords(Keywords::FLYING)),
            ]),
        ))
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Fixed(5),
        })])
    .card();

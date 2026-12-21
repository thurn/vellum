// Generated from the card store by `just card header`: notes go below the end marker.
//! Thundering Rebuke {1}{R}
//! Sorcery
//!
//! Thundering Rebuke deals 4 damage to target creature or planeswalker.
// End of the generated card header.
// Phase draft c2e16476c76b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThunderingRebuke
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::PLANESWALKER),
            ]),
        ))
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Fixed(4),
        })])
    .card();

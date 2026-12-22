// Generated from the card store by `just card header`: notes go below the end marker.
//! Fanged Flames {1}{R}
//! Sorcery
//!
//! Devoid (This card has no color.)
//! Fanged Flames deals 4 damage to target creature or planeswalker. If that creature or
//! planeswalker would die this turn, exile it instead.
// End of the generated card header.
// Phase draft 8b2ca8eaa90a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FangedFlames
    .keywords(Keywords::DEVOID)
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::PLANESWALKER),
            ]),
        ))
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(4),
            },
            exile_instead_if_dies_this_turn(target()),
        ]))])
    .card();

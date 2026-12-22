// Generated from the card store by `just card header`: notes go below the end marker.
//! Fated Conflagration {1}{R}{R}{R}
//! Instant
//!
//! Fated Conflagration deals 5 damage to target creature or planeswalker. If it's your turn, scry
//! 2.
// End of the generated card header.
// Phase draft f7365f2d980f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FatedConflagration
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
                amount: Amount::Fixed(5),
            },
            if_then(Condition::TurnOf(Players::You), &scry(you(), 2)),
        ]))])
    .card();

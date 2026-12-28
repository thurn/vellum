// Generated from the card store by `just card header`: notes go below the end marker.
//! Pulse of the Forge {1}{R}{R}
//! Instant
//!
//! Pulse of the Forge deals 4 damage to target player or planeswalker. Then if that player or that
//! planeswalker's controller has more life than you, return Pulse of the Forge to its owner's hand.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::PulseOfTheForge
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::PermanentOrPlayer,
            Filter::Types(Types::PLANESWALKER),
        ))
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::target(SpecIx::new(0)),
                amount: Amount::Fixed(4),
            },
            if_then(
                Condition::Compare(
                    Amount::Life(Players::TargetOrController(SpecIx::new(0))),
                    Comparison::MoreThan,
                    Amount::Life(Players::You),
                ),
                &return_to_hand(this()),
            ),
        ]))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::StopThen])
        .refers(&[(1, Reference::It)])])
    .card();

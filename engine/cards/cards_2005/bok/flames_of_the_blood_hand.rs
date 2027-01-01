// Generated from the card store by `just card header`: notes go below the end marker.
//! Flames of the Blood Hand {2}{R}
//! Instant
//!
//! Flames of the Blood Hand deals 4 damage to target player or planeswalker. The damage can't be
//! prevented. If that player or that planeswalker's controller would gain life this turn, that
//! player gains no life instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;
use vellum_card::TargetKind;

pub static CARD: CardDef = Printed::FlamesOfTheBloodHand
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::PermanentOrPlayer,
            Filter::Types(Types::PLANESWALKER),
        ))
        .effect(&sequence(&[
            Effect::Damage(DamageInstruction::DealDamageUnpreventable {
                to: Recipients::target(SpecIx::new(0)),
                amount: Amount::Fixed(4),
            }),
            Effect::ForEachPlayer {
                players: Players::TargetOrController(SpecIx::new(0)),
                starting_with_you: false,
                effect: &cant_gain_life(Players::ThatPlayer, Duration::EndOfTurn),
            },
        ]))])
    .card();

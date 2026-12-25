// Generated from the card store by `just card header`: notes go below the end marker.
//! Smite the Deathless {1}{R}
//! Instant
//!
//! Smite the Deathless deals 3 damage to target creature. That creature loses indestructible until
//! end of turn. If that creature would die this turn, exile it instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SmiteTheDeathless
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(3),
            },
            modify(
                target(),
                &[Modification::LoseKeywords(Keywords::INDESTRUCTIBLE)],
                Duration::EndOfTurn,
            ),
            exile_instead_if_dies_this_turn(target()),
        ]))])
    .card();

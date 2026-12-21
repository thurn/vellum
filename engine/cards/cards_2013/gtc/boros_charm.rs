// Generated from the card store by `just card header`: notes go below the end marker.
//! Boros Charm {R}{W}
//! Instant
//!
//! Choose one —
//! • Boros Charm deals 4 damage to target player or planeswalker.
//! • Permanents you control gain indestructible until end of turn.
//! • Target creature gains double strike until end of turn.
// End of the generated card header.
// Phase draft 185fd3970a00: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BorosCharm
    .abilities(&[Ability::modal(&Modal {
        tiered: false,
        choose: ModeCount::ONE,
        repeat: false,
        extra: None,
        modes: &[
            Mode::new(
                &deal_damage_to_any_target(4),
                &[TargetSpec::one(
                    TargetKind::PermanentOrPlayer,
                    Filter::Types(Types::PLANESWALKER),
                )],
            ),
            Mode::new(
                &modify(
                    permanents(Filter::Whose(&Players::You)),
                    &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
                    Duration::EndOfTurn,
                ),
                &[],
            ),
            Mode::new(
                &modify(
                    target(),
                    &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
                    Duration::EndOfTurn,
                ),
                &[TargetSpec::creature()],
            ),
        ],
        spree: false,
    })])
    .card();

// Generated from the card store by `just card header`: notes go below the end marker.
//! Team Tactics {1}{R}
//! Instant
//!
//! Teamwork 1 (As an additional cost to cast this spell, you may tap any number of creatures you
//! control with total power 1 or more.)
//! Target creature gains double strike until end of turn. If this spell was cast using teamwork,
//! that creature also gains trample until end of turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TeamTactics
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
                Duration::EndOfTurn,
            ),
            if_then(
                Condition::Paid(CastingKind::Teamwork),
                &modify(
                    target(),
                    &[Modification::AddKeywords(Keywords::TRAMPLE)],
                    Duration::EndOfTurn,
                ),
            ),
        ]))])
    .casting(&[CastingOption::Teamwork(1)])
    .card();

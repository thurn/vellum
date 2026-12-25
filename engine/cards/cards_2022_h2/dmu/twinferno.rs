// Generated from the card store by `just card header`: notes go below the end marker.
//! Twinferno {1}{R}
//! Instant
//!
//! Choose one —
//! • When you cast your next instant or sorcery spell this turn, copy that spell. You may choose
//! new targets for the copy.
//! • Target creature you control gains double strike until end of turn. (It deals both first-strike
//! and regular combat damage.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
pub static CARD: CardDef = Printed::Twinferno
    .abilities(&[
        Ability::modal(&Modal::choose_one(&[
            Mode::new(&delay(1), &[]),
            Mode::new(
                &modify(
                    target(),
                    &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
                    Duration::EndOfTurn,
                ),
                &[TargetSpec::permanent(creature_you_control())],
            ),
        ])),
        Ability::triggered(&Trigger::casts(Players::You, instant_or_sorcery()).next_this_turn())
            .effect(&copy_spell(Objects::TriggeredOn)),
    ])
    .card();

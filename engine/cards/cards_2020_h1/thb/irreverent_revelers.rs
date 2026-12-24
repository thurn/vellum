// Generated from the card store by `just card header`: notes go below the end marker.
//! Irreverent Revelers {2}{R}
//! Creature — Satyr, 2/2
//!
//! When this creature enters, choose one —
//! • Destroy target artifact.
//! • This creature gains haste until end of turn.
// End of the generated card header.
// Provisional (unread 3f537d753ae6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IrreverentRevelers
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS).choosing(&Modal::choose_one(&[
            Mode::new(
                &destroy(target()),
                &[TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::Types(Types::ARTIFACT),
                )],
            ),
            Mode::new(
                &modify(
                    this(),
                    &[Modification::AddKeywords(Keywords::HASTE)],
                    Duration::EndOfTurn,
                ),
                &[],
            ),
        ])),
    ])
    .card();

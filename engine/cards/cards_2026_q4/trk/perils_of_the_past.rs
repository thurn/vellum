// Generated from the card store by `just card header`: notes go below the end marker.
//! Perils of the Past {1}{R}
//! Instant
//!
//! Choose one —
//! • Use the Relic — Target creature gets +3/+2 until end of turn.
//! • Destroy the Relic — Destroy target artifact.
// End of the generated card header.
// Provisional (unread 51c4d85e88bd, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PerilsOfThePast
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &modify(
                target(),
                &[Modification::ModifyPt(3, 2)],
                Duration::EndOfTurn,
            ),
            &[TargetSpec::creature()],
        )
        .costed(ManaCost::NONE, Some("Use the Relic")),
        Mode::new(
            &destroy(target()),
            &[TargetSpec::one(
                TargetKind::Permanent,
                Filter::Types(Types::ARTIFACT),
            )],
        )
        .costed(ManaCost::NONE, Some("Destroy the Relic")),
    ]))])
    .card();

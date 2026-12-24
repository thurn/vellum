// Generated from the card store by `just card header`: notes go below the end marker.
//! Artful Takedown {2}{U}{B}
//! Instant
//!
//! Choose one or both —
//! • Tap target creature.
//! • Target creature gets -2/-4 until end of turn.
// End of the generated card header.
// Provisional (unread 914e3b85e8ba, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArtfulTakedown
    .abilities(&[Ability::modal(&Modal::choose(
        ModeCount::range(1, 2),
        &[
            Mode::new(&Effect::Tap(target()), &[TargetSpec::creature()]),
            Mode::new(
                &modify(
                    target(),
                    &[Modification::ModifyPt(-2, -4)],
                    Duration::EndOfTurn,
                ),
                &[TargetSpec::creature()],
            ),
        ],
    ))])
    .card();

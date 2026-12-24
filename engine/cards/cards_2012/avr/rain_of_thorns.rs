// Generated from the card store by `just card header`: notes go below the end marker.
//! Rain of Thorns {4}{G}{G}
//! Sorcery
//!
//! Choose one or more —
//! • Destroy target artifact.
//! • Destroy target enchantment.
//! • Destroy target land.
// End of the generated card header.
// Provisional (unread b360d9a482af, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RainOfThorns
    .abilities(&[Ability::modal(&Modal::choose(
        ModeCount::range(1, 3),
        &[
            Mode::new(
                &destroy(target()),
                &[TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::Types(Types::ARTIFACT),
                )],
            ),
            Mode::new(
                &destroy(target()),
                &[TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::Types(Types::ENCHANTMENT),
                )],
            ),
            Mode::new(
                &destroy(target()),
                &[TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::Types(Types::LAND),
                )],
            ),
        ],
    ))])
    .card();

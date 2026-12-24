// Generated from the card store by `just card header`: notes go below the end marker.
//! Crush Contraband {3}{W}
//! Instant
//!
//! Choose one or both —
//! • Exile target artifact.
//! • Exile target enchantment.
// End of the generated card header.
// Provisional (unread 20c0774eec31, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CrushContraband
    .abilities(&[Ability::modal(&Modal::choose(
        ModeCount::range(1, 2),
        &[
            Mode::new(
                &exile(target()),
                &[TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::Types(Types::ARTIFACT),
                )],
            ),
            Mode::new(
                &exile(target()),
                &[TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::Types(Types::ENCHANTMENT),
                )],
            ),
        ],
    ))])
    .card();

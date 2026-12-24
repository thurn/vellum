// Generated from the card store by `just card header`: notes go below the end marker.
//! Crushing Vines {2}{G}
//! Instant
//!
//! Choose one —
//! • Destroy target creature with flying.
//! • Destroy target artifact.
// End of the generated card header.
// Provisional (unread ec70b148115c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CrushingVines
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &destroy(target()),
            &[TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Keywords(Keywords::FLYING),
                ]),
            )],
        ),
        Mode::new(
            &destroy(target()),
            &[TargetSpec::one(
                TargetKind::Permanent,
                Filter::Types(Types::ARTIFACT),
            )],
        ),
    ]))])
    .card();

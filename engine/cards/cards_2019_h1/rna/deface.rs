// Generated from the card store by `just card header`: notes go below the end marker.
//! Deface {R}
//! Sorcery
//!
//! Choose one —
//! • Destroy target artifact.
//! • Destroy target creature with defender.
// End of the generated card header.
// Provisional (unread 898d3950b5bc, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Deface
    .abilities(&[Ability::modal(&Modal::choose_one(&[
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
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Keywords(Keywords::DEFENDER),
                ]),
            )],
        ),
    ]))])
    .card();

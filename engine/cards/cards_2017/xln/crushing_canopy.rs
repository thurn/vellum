// Generated from the card store by `just card header`: notes go below the end marker.
//! Crushing Canopy {2}{G}
//! Instant
//!
//! Choose one —
//! • Destroy target creature with flying.
//! • Destroy target enchantment.
// End of the generated card header.
// Provisional (unread 284d60d30f3e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CrushingCanopy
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
                Filter::Types(Types::ENCHANTMENT),
            )],
        ),
    ]))])
    .card();

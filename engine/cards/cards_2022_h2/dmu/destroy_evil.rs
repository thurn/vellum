// Generated from the card store by `just card header`: notes go below the end marker.
//! Destroy Evil {1}{W}
//! Instant
//!
//! Choose one —
//! • Destroy target creature with toughness 4 or greater.
//! • Destroy target enchantment.
// End of the generated card header.
// Provisional (unread b13b07d294cf, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DestroyEvil
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &destroy(target()),
            &[TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), toughness_at_least(4)]),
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

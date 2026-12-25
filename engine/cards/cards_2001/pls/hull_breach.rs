// Generated from the card store by `just card header`: notes go below the end marker.
//! Hull Breach {R}{G}
//! Sorcery
//!
//! Choose one —
//! • Destroy target artifact.
//! • Destroy target enchantment.
//! • Destroy target artifact and target enchantment.
// End of the generated card header.
// Provisional (unread 27947015e276, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HullBreach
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
                Filter::Types(Types::ENCHANTMENT),
            )],
        ),
        Mode::new(
            &destroy(Objects::And(&target(), &nth_target(1))),
            &[
                TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::ARTIFACT)),
                TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::ENCHANTMENT)),
            ],
        ),
    ]))])
    .card();

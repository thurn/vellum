// Generated from the card store by `just card header`: notes go below the end marker.
//! Start from Scratch {2}{R}
//! Sorcery — Lesson
//!
//! Choose one —
//! • Start from Scratch deals 1 damage to any target.
//! • Destroy target artifact.
// End of the generated card header.
// Provisional (unread 84023397ccd6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StartFromScratch
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(&deal_damage_to_any_target(1), &[TargetSpec::any_target()]),
        Mode::new(
            &destroy(target()),
            &[TargetSpec::one(
                TargetKind::Permanent,
                Filter::Types(Types::ARTIFACT),
            )],
        ),
    ]))])
    .card();

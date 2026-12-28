// Generated from the card store by `just card header`: notes go below the end marker.
//! Sideswipe {1}{R}
//! Instant
//!
//! You may change any targets of target Arcane spell.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Sideswipe
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Spell,
            Filter::Subtype(Subtype::Arcane),
        ))
        .effect(&Effect::OnStack(StackEffect::ChangeTargets {
            of: target(),
            how: TargetChange::ChooseNew,
        }))])
    .card();

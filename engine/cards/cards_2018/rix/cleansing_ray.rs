// Generated from the card store by `just card header`: notes go below the end marker.
//! Cleansing Ray {1}{W}
//! Sorcery
//!
//! Choose one —
//! • Destroy target Vampire.
//! • Destroy target enchantment.
// End of the generated card header.
// Provisional (unread 6051000cff00, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CleansingRay
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &destroy(target()),
            &[TargetSpec::one(
                TargetKind::Permanent,
                Filter::Subtype(Subtype::Vampire),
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

// Generated from the card store by `just card header`: notes go below the end marker.
//! Cleansing Ray {1}{W}
//! Sorcery
//!
//! Choose one —
//! • Destroy target Vampire.
//! • Destroy target enchantment.
// End of the generated card header.
// Phase draft 3d029614cdef: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CleansingRay
    .abilities(&[Ability::modal(&Modal {
        tiered: false,
        choose: ModeCount::ONE,
        repeat: false,
        extra: None,
        modes: &[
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
        ],
        spree: false,
    })])
    .card();

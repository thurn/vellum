// Generated from the card store by `just card header`: notes go below the end marker.
//! Bant Charm {G}{W}{U}
//! Instant
//!
//! Choose one —
//! • Destroy target artifact.
//! • Put target creature on the bottom of its owner's library.
//! • Counter target instant spell.
// End of the generated card header.
// Provisional (unread ef3f7cf65014, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BantCharm
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &destroy(target()),
            &[TargetSpec::one(
                TargetKind::Permanent,
                Filter::Types(Types::ARTIFACT),
            )],
        ),
        Mode::new(
            &put_into_library(target(), LibraryPosition::Bottom),
            &[TargetSpec::creature()],
        ),
        Mode::new(
            &counter(target()),
            &[TargetSpec::one(
                TargetKind::Spell,
                Filter::Types(Types::INSTANT),
            )],
        ),
    ]))])
    .card();

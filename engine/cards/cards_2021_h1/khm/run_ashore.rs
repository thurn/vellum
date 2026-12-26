// Generated from the card store by `just card header`: notes go below the end marker.
//! Run Ashore {4}{U}{U}
//! Instant
//!
//! Choose one or both —
//! • The owner of target nonland permanent puts it on their choice of the top or bottom of their
//! library.
//! • Return target nonland permanent to its owner's hand.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RunAshore
    .abilities(&[Ability::modal(&Modal::choose(
        ModeCount::range(1, 2),
        &[
            Mode::new(
                &put_into_library(target(), LibraryPosition::TopOrBottom),
                &[TargetSpec::one(TargetKind::Permanent, nonland())],
            ),
            Mode::new(
                &return_to_hand(target()),
                &[TargetSpec::one(TargetKind::Permanent, nonland())],
            ),
        ],
    ))])
    .card();

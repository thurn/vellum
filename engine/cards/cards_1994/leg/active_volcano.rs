// Generated from the card store by `just card header`: notes go below the end marker.
//! Active Volcano {R}
//! Instant
//!
//! Choose one —
//! • Destroy target blue permanent.
//! • Return target Island to its owner's hand.
// End of the generated card header.
// Provisional (unread 6eb34c8f01d3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ActiveVolcano
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &destroy(target()),
            &[TargetSpec::one(
                TargetKind::Permanent,
                Filter::Colors(Colors::BLUE),
            )],
        ),
        Mode::new(
            &return_to_hand(target()),
            &[TargetSpec::one(
                TargetKind::Permanent,
                Filter::Subtype(Subtype::Island),
            )],
        ),
    ]))])
    .card();

// Generated from the card store by `just card header`: notes go below the end marker.
//! Flash Flood {U}
//! Instant
//!
//! Choose one —
//! • Destroy target red permanent.
//! • Return target Mountain to its owner's hand.
// End of the generated card header.
// Provisional (unread 3f3594087afc, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FlashFlood
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &destroy(target()),
            &[TargetSpec::one(
                TargetKind::Permanent,
                Filter::Colors(Colors::RED),
            )],
        ),
        Mode::new(
            &return_to_hand(target()),
            &[TargetSpec::one(
                TargetKind::Permanent,
                Filter::Subtype(Subtype::Mountain),
            )],
        ),
    ]))])
    .card();

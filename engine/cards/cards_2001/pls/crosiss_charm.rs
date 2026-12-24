// Generated from the card store by `just card header`: notes go below the end marker.
//! Crosis's Charm {U}{B}{R}
//! Instant
//!
//! Choose one —
//! • Return target permanent to its owner's hand.
//! • Destroy target nonblack creature. It can't be regenerated.
//! • Destroy target artifact.
// End of the generated card header.
// Provisional (unread 9b2af596ac3f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CrosissCharm
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &return_to_hand(target()),
            &[TargetSpec::one(TargetKind::Permanent, Filter::Any)],
        ),
        Mode::new(
            &destroy_without_regeneration(target()),
            &[TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Not(&Filter::Colors(Colors::BLACK)),
                ]),
            )],
        ),
        Mode::new(
            &destroy(target()),
            &[TargetSpec::one(
                TargetKind::Permanent,
                Filter::Types(Types::ARTIFACT),
            )],
        ),
    ]))])
    .card();

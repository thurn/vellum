// Generated from the card store by `just card header`: notes go below the end marker.
//! Urza's Rebuff {1}{U}{U}
//! Instant
//!
//! Choose one —
//! • Counter target spell.
//! • Tap up to two target creatures.
// End of the generated card header.
// Provisional (unread 9ef046faf0a7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UrzasRebuff
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(&counter(target()), &[TargetSpec::spell()]),
        Mode::new(
            &Effect::Tap(target()),
            &[TargetSpec::up_to(
                2,
                TargetKind::Permanent,
                Filter::Types(Types::CREATURE),
            )],
        ),
    ]))])
    .card();

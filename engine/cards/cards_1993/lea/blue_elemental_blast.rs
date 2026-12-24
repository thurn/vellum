// Generated from the card store by `just card header`: notes go below the end marker.
//! Blue Elemental Blast {U}
//! Instant
//!
//! Choose one —
//! • Counter target red spell.
//! • Destroy target red permanent.
// End of the generated card header.
// Provisional (unread 8b27ef935568, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlueElementalBlast
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &counter(target()),
            &[TargetSpec::one(
                TargetKind::Spell,
                Filter::Colors(Colors::RED),
            )],
        ),
        Mode::new(
            &destroy(target()),
            &[TargetSpec::one(
                TargetKind::Permanent,
                Filter::Colors(Colors::RED),
            )],
        ),
    ]))])
    .card();

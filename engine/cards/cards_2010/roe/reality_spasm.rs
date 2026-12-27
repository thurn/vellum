// Generated from the card store by `just card header`: notes go below the end marker.
//! Reality Spasm {X}{U}{U}
//! Instant
//!
//! Choose one —
//! • Tap X target permanents.
//! • Untap X target permanents.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RealitySpasm
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &Effect::Tap(target()),
            &[TargetSpec::exactly_x(TargetKind::Permanent, Filter::Any)],
        ),
        Mode::new(
            &Effect::Untap(target()),
            &[TargetSpec::exactly_x(TargetKind::Permanent, Filter::Any)],
        ),
    ]))])
    .card();

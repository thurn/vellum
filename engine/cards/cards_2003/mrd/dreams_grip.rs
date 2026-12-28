// Generated from the card store by `just card header`: notes go below the end marker.
//! Dream's Grip {U}
//! Instant
//!
//! Choose one —
//! • Tap target permanent.
//! • Untap target permanent.
//! Entwine {1} (Choose both if you pay the entwine cost.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DreamsGrip
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &Effect::Tap(target()),
            &[TargetSpec::permanent(Filter::Any)],
        ),
        Mode::new(
            &Effect::Untap(target()),
            &[TargetSpec::permanent(Filter::Any)],
        ),
    ]))])
    .casting(&[CastingOption::Entwine {
        cost: mana("{1}"),
        parts: &[],
    }])
    .card();

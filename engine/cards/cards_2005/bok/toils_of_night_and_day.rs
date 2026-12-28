// Generated from the card store by `just card header`: notes go below the end marker.
//! Toils of Night and Day {2}{U}
//! Instant — Arcane
//!
//! You may tap or untap target permanent, then you may tap or untap another target permanent.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static TAP_OR_UNTAP_FIRST: Effect = if_else(
    Condition::Is(nth_target(0), Filter::Tapped),
    &Effect::Untap(nth_target(0)),
    &Effect::Tap(nth_target(0)),
);
static TAP_OR_UNTAP_SECOND: Effect = if_else(
    Condition::Is(nth_target(1), Filter::Tapped),
    &Effect::Untap(nth_target(1)),
    &Effect::Tap(nth_target(1)),
);

pub static CARD: CardDef = Printed::ToilsOfNightAndDay
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::permanent(Filter::Any),
            TargetSpec::permanent(Filter::Any).distinct(),
        ])
        .effect(&sequence(&[
            may(you(), &TAP_OR_UNTAP_FIRST),
            may(you(), &TAP_OR_UNTAP_SECOND),
        ]))])
    .card();

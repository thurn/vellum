// Generated from the card store by `just card header`: notes go below the end marker.
//! Captain's Maneuver {X}{R}{W}
//! Instant
//!
//! The next X damage that would be dealt to target creature, planeswalker, or player this turn is
//! dealt to another target creature, planeswalker, or player instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

/// "Target creature, planeswalker, or player."
const ONE: TargetSpec = TargetSpec::one(
    TargetKind::PermanentOrPlayer,
    Filter::AnyOf(&[
        Filter::Types(Types::CREATURE),
        Filter::Types(Types::PLANESWALKER),
    ]),
);

pub static CARD: CardDef = Printed::CaptainsManeuver
    .abilities(&[Ability::spell().targeting(&[ONE, ONE.distinct()]).effect(
        &Effect::ReplaceDamage {
            matching: &DamageMatch {
                source: Filter::Any,
                to: Some(Recipients::target(SpecIx::new(0))),
                combat: None,
            },
            rewrite: Rewrite::RedirectNext {
                amount: RedirectedAmount::Of(&Amount::X),
                to: Recipients::target(SpecIx::new(1)),
                choose_source: false,
            },
            duration: Duration::EndOfTurn,
        },
    )])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}

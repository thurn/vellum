// Generated from the card store by `just card header`: notes go below the end marker.
//! Grappling Kraken {4}{U}{U}
//! Creature — Kraken, 5/6
//!
//! Landfall — Whenever a land you control enters, tap target creature an opponent controls and put
//! a stun counter on it. (If a permanent with a stun counter would become untapped, remove one from
//! it instead.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::GrapplingKraken
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .landfall()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ]),
        ))
        .effect(&sequence(&[
            Effect::Tap(target()),
            add_counters(target(), CounterKind::Stun, 1),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}

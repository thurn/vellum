// Generated from the card store by `just card header`: notes go below the end marker.
//! Crashing Wave {U}{U}
//! Sorcery
//!
//! As an additional cost to cast this spell, waterbend {X}. (While paying a waterbend cost, you can
//! tap your artifacts and creatures to help. Each one pays for {1}.)
//! Tap up to X target creatures, then distribute three stun counters among any number of tapped
//! creatures your opponents control. (If a permanent with a stun counter would become untapped,
//! remove one from it instead.)
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CrashingWave
    .additional_cost(&[CostPart::OneOf(&[Cost::of(
        ManaCost::X,
        &[CostPart::waterbend_x()],
    )])])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to_x(TargetKind::Permanent, creature()))
        .effect(&sequence(&[
            Effect::Tap(target()),
            distribute_among(
                permanents(Filter::All(&[
                    Filter::Tapped,
                    creature(),
                    Filter::Whose(&Players::EachOpponent),
                ])),
                CounterKind::Stun,
                3,
            ),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const WAVE: &str = Card::CrashingWave;

    pub const SCENARIOS: &[Scenario] =
        &[Scenario::new("No stun counter need be put on any creature")
            .hand(P0, &[WAVE])
            .battlefield(P0, &[Card::Island, Card::Island, Card::Island])
            .battlefield(P1, &[Prop::GreenCreature])
            .actions(&[
                ME.casts(WAVE),
                ME.x(1),
                ME.target_count(1),
                Resolve,
                ME.no(),
                THEM.counters(Prop::GreenCreature, CounterKind::Stun, 0),
            ])];
}

// Generated from the card store by `just card header`: notes go below the end marker.
//! Spinny Ride
//! Artifact — Attraction
//!
//! Visit — Tap target creature an opponent controls.
// End of the generated card header.
// Provisional (proof, no-oracle, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpinnyRide
    .abilities(&[
        visit(&Effect::Tap(target())).target(&TargetSpec::permanent(Filter::All(&[
            creature(),
            Filter::Whose(&Players::EachOpponent),
        ]))),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const RIDE: &str = Card::SpinnyRide;
    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Spinny Ride taps a creature of an opponent")
            .battlefield(P0, &[RIDE, Prop::Vanilla])
            .battlefield(P1, &[Prop::Vanilla, Prop::Flier])
            .visits(P0, 6)
            .actions(&[
                ME.targets(Prop::Flier),
                Resolve,
                THEM.tapped(Prop::Flier, 1),
                THEM.tapped(Prop::Vanilla, 0),
            ]),
        Scenario::new("Spinny Ride with no opposing creature taps nothing")
            .battlefield(P0, &[RIDE, Prop::Vanilla])
            .visits(P0, 6)
            .actions(&[ME.tapped(Prop::Vanilla, 0)]),
    ];
}

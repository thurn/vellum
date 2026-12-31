// Generated from the card store by `just card header`: notes go below the end marker.
//! Time and Tide {U}{U}
//! Instant
//!
//! Simultaneously, all phased-out creatures phase in and all creatures with phasing phase out.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TimeAndTide
    .abilities(&[Ability::spell().effect(&Effect::Keyword(&phase_swap(&creature())))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const IMP: &str = Card::TeferisImp;
    const BEARS: &str = Card::GrizzlyBears;
    const RIPPLE: &str = Card::RealityRipple;

    pub const SCENARIOS: &[Scenario] = &[
        // XMage has a creature with phasing that starts on the battlefield phase out before the first
        // main phase, so the Imp is cast.
        Scenario::new("a phased-out creature trades places with one that has phasing")
            .interaction(&[IMP, RIPPLE])
            .battlefield(
                P0,
                &[
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    BEARS,
                ],
            )
            .hand(P0, &[IMP, RIPPLE, Card::TimeAndTide])
            .actions(&[
                ME.casts(IMP),
                Resolve,
                ME.casts(RIPPLE),
                ME.targets(BEARS),
                Resolve,
                ME.controls(BEARS, 0),
                ME.casts(Card::TimeAndTide),
                Resolve,
                ME.controls(BEARS, 1),
                ME.controls(IMP, 0),
            ]),
        // "Tap that creature as it phases in this way" is said of its return as Oubliette leaves.
        Scenario::new("a creature that Oubliette phased out comes back untapped")
            .interaction(&[Card::Oubliette])
            .battlefield(
                P0,
                &[
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Island,
                    Card::Island,
                ],
            )
            .battlefield(P1, &[BEARS])
            .hand(P0, &[Card::Oubliette, Card::TimeAndTide])
            .actions(&[
                ME.casts(Card::Oubliette),
                Resolve,
                Resolve,
                THEM.controls(BEARS, 0),
                ME.casts(Card::TimeAndTide),
                Resolve,
                THEM.controls(BEARS, 1),
                THEM.tapped(BEARS, 0),
            ]),
    ];
}

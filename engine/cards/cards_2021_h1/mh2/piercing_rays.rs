// Generated from the card store by `just card header`: notes go below the end marker.
//! Piercing Rays {1}{W}
//! Sorcery
//!
//! Exile target tapped creature.
//! Forecast — {2}{W}, Reveal this card from your hand: Tap target untapped creature. (Activate this
//! ability only during your upkeep and only once each turn.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static UNTAPPED_CREATURE: TargetSpec = TargetSpec::one(
    TargetKind::Permanent,
    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Not(&Filter::Tapped)]),
);

pub static CARD: CardDef = Printed::PiercingRays
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Tapped]),
            ))
            .effect(&exile(target())),
        Ability::forecast(mana("{2}{W}"), &UNTAPPED_CREATURE, &Effect::Tap(target())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const RAYS: &str = Card::PiercingRays;
    const BEARS: &str = Card::GrizzlyBears;

    pub const SCENARIOS: &[Scenario] = &[
        // Forecast is used from the hand, where the card stays and remembers the use.
        Scenario::new("forecast taps a creature once each upkeep")
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(P0, &[Card::Plains; 6])
            .battlefield(P1, &[BEARS])
            .hand(P0, &[RAYS])
            .actions(&[
                ME.activates(RAYS, 1),
                stack(0),
                THEM.tapped(BEARS, 1),
                ME.can_activate(RAYS, false),
            ]),
    ];
}

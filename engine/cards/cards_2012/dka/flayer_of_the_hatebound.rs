// Generated from the card store by `just card header`: notes go below the end marker.
//! Flayer of the Hatebound {5}{R}
//! Creature — Devil, 4/2
//!
//! Undying (When this creature dies, if it had no +1/+1 counters on it, return it to the
//! battlefield under its owner's control with a +1/+1 counter on it.)
//! Whenever this creature or another creature enters from your graveyard, that creature deals
//! damage equal to its power to any target.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

/// "This creature or another creature enters from your graveyard": only your own cards are in
/// your graveyard.
const FROM_YOUR_GRAVEYARD: Trigger = Trigger::of(
    TriggerEvent::EntersFrom(Zone::Graveyard),
    Subject::ThisOr(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Owned(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::FlayerOfTheHatebound
    .abilities(&[
        Ability::undying(),
        Ability::triggered(&FROM_YOUR_GRAVEYARD)
            .target(&TargetSpec::any_target())
            .effect(&damage_from(
                Objects::TriggeredOn,
                &Recipients::target(vellum_card::SpecIx::new(0)),
                Amount::Power(Objects::TriggeredOn),
            )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
Scenario::new("Flayer of the Hatebound does not trigger for an opponent's creature returning from the graveyard")
    .interaction(&[Card::ReassemblingSkeleton])
    .seed(0)
    .at(1, P0, TurnStep::Upkeep)
    .battlefield(P0, &[Card::FlayerOfTheHatebound])
    .library(P0, &[Card::Island; 20])
    .battlefield(P1, &[Card::Swamp, Card::Swamp])
    .graveyard(P1, &[Card::ReassemblingSkeleton])
    .library(P1, &[Card::Island; 20])
    .actions(&[
        Action::pass(P1),
        Action::pass(P1),
        Action::activate(P1, Card::ReassemblingSkeleton, 0),
        Action::AdvanceTo { turn: 1, step: TurnStep::BeginningOfCombat },
        Action::assert(Assertion::Life { player: P0, life: 20 }),
        Action::assert(Assertion::Life { player: P1, life: 20 }),
        Action::assert(Assertion::Controls { player: P0, card: Card::FlayerOfTheHatebound, count: 1 }),
        Action::assert(Assertion::Controls { player: P1, card: Card::ReassemblingSkeleton, count: 1 }),
        Action::assert(Assertion::Pt { player: P0, card: Card::FlayerOfTheHatebound, token: false, power: 4, toughness: 2 }),
    ]),
    ];
}

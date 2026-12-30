// Generated from the card store by `just card header`: notes go below the end marker.
//! Nesting Dovehawk {3}{W}
//! Creature — Bird, 2/2
//!
//! Flying
//! At the beginning of combat on your turn, populate. (Create a token that's a copy of a creature
//! token you control.)
//! Whenever a creature token you control enters, put a +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "A creature token you control".
const YOUR_CREATURE_TOKEN: Filter = Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::You),
    Filter::Token,
]);

pub static CARD: CardDef = Printed::NestingDovehawk
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .effect(&populate()),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Enters,
                    vellum_card::Subject::A(YOUR_CREATURE_TOKEN),
                )
            },
        )
        .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const HAWK: &str = Card::NestingDovehawk;
    const OTHARRI: &str = Card::OtharriSunsGlory;
    const REBEL: &str = "Rebel Token";

    pub const SCENARIOS: &[Scenario] = &[
        // The Rebel enters tapped and attacking, and populate's copy of it enters on the next
        // turn: the Dovehawk gets a counter for each.
        Scenario::new("Populate copies your token and the copy grows the Dovehawk")
            .interaction(&[OTHARRI])
            .permanents(P0, &[Permanent::new(HAWK).sick(), Permanent::new(OTHARRI)])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                Resolve,
                ME.passes(),
                ME.attacks_with(OTHARRI),
                Resolve,
                Resolve,
                ME.counters(HAWK, CounterKind::PlusOne, 1),
                advance_to(3, TurnStep::BeginningOfCombat),
                Resolve,
                Resolve,
                ME.controls(REBEL, 2),
                ME.counters(HAWK, CounterKind::PlusOne, 2),
            ]),
    ];
}

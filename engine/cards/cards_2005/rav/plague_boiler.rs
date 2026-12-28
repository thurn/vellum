// Generated from the card store by `just card header`: notes go below the end marker.
//! Plague Boiler {3}
//! Artifact
//!
//! At the beginning of your upkeep, put a plague counter on this artifact.
//! {1}{B}{G}: Put a plague counter on this artifact or remove a plague counter from it.
//! When this artifact has three or more plague counters on it, sacrifice it. If you do, destroy all
//! nonland permanents.
// End of the generated card header.
// Provisional (proof, no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef =
    Printed::PlagueBoiler
        .abilities(&[
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
                .effect(&add_counters(this(), CounterKind::Plague, 1)),
            // With no counter on it, removing one can't be chosen.
            Ability::activated(Cost::mana(mana("{1}{B}{G}"))).effect(&if_else(
                Condition::Compare(
                    Amount::Counters(Objects::This, CounterKind::Plague),
                    Comparison::AtLeast,
                    Amount::Fixed(1),
                ),
                &one_of(&[
                    add_counters(this(), CounterKind::Plague, 1),
                    remove_counters(this(), CounterKind::Plague, 1),
                ]),
                &add_counters(this(), CounterKind::Plague, 1),
            )),
            Ability::triggered(&Trigger::state(&Condition::Compare(
                Amount::Counters(Objects::This, CounterKind::Plague),
                Comparison::AtLeast,
                Amount::Fixed(3),
            )))
            .effect(&sequence(&[
                sacrifice(this()),
                if_then(Condition::Did, &destroy(permanents(nonland()))),
            ])),
        ])
        .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BOILER: &str = Card::PlagueBoiler;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Plague Boiler removes its last counter, then can only add one")
                .permanents(
                    P0,
                    &[Permanent::new(BOILER).counters(CounterKind::Plague, 1)],
                )
                .battlefield(
                    P0,
                    &[
                        Card::Swamp,
                        Card::Swamp,
                        Card::Forest,
                        Card::Forest,
                        Card::Swamp,
                        Card::Forest,
                    ],
                )
                .actions(&[
                    ME.activates(BOILER, 1),
                    Resolve,
                    ME.answers(DecisionKind::Mode, Pick::Number { n: 1 }),
                    ME.counters(BOILER, CounterKind::Plague, 0),
                    // With no counter on it, adding one is not a choice.
                    ME.activates(BOILER, 1),
                    Resolve,
                    ME.counters(BOILER, CounterKind::Plague, 1),
                ]),
        ];
}

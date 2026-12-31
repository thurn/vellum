// Generated from the card store by `just card header`: notes go below the end marker.
//! The Ozolith {1}
//! Legendary Artifact
//!
//! Whenever a creature you control leaves the battlefield, if it had counters on it, put those
//! counters on The Ozolith.
//! At the beginning of combat on your turn, if The Ozolith has counters on it, you may move all
//! counters from The Ozolith onto target creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

const LEFT: Trigger = Trigger::of(TriggerEvent::Leaves, Subject::A(creature_you_control()));

const COMBAT: Trigger = Trigger::step(TurnStep::BeginningOfCombat, Players::You);

pub static CARD: CardDef = Printed::TheOzolith
    .abilities(&[
        Ability::triggered(&LEFT)
            .only_if(&Condition::Is(Objects::TriggeredOn, with_any_counter()))
            .effect(&put_counters_of(Objects::TriggeredOn, this())),
        Ability::triggered(&COMBAT)
            .only_if(&Condition::Is(this(), with_any_counter()))
            .target(&TargetSpec::creature())
            .effect(&may(
                you(),
                &Effect::Keyword(&KeywordEffect::MoveAllCounters {
                    from: this(),
                    to: target(),
                }),
            )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("the ozolith keeps its counters when tatterkite can't have them")
            .interaction(&["Tatterkite"])
            .permanents(
                P0,
                &[
                    Permanent::new("The Ozolith").counters(CounterKind::PlusOne, 2),
                    Permanent::new("Tatterkite"),
                ],
            )
            .at(1, P0, TurnStep::PrecombatMain)
            .actions(&[
                Action::pass(P0),
                Action::pass(P1),
                Action::pass(P0),
                Action::pass(P1),
                Action::answer(P0, DecisionKind::YesNo, Pick::Yes),
                Action::assert(Assertion::Counters {
                    player: P0,
                    card: "The Ozolith",
                    kind: CounterKind::PlusOne,
                    count: 2,
                }),
                Action::assert(Assertion::Counters {
                    player: P0,
                    card: "Tatterkite",
                    kind: CounterKind::PlusOne,
                    count: 0,
                }),
            ]),
    ];
}

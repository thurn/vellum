// Generated from the card store by `just card header`: notes go below the end marker.
//! Assaultron Dominator {1}{R}
//! Artifact Creature — Robot, 2/2
//!
//! When this creature enters, you get {E}{E} (two energy counters).
//! Whenever an artifact creature you control attacks, you may pay {E}. If you do, put your choice
//! of a +1/+1, first strike, or trample counter on that creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

const AN_ARTIFACT_CREATURE_OF_YOURS: Trigger = Trigger::of(
    TriggerEvent::Attacks,
    Subject::A(Filter::All(&[
        Filter::Types(Types::ARTIFACT),
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::AssaultronDominator
    .abilities(&[
        when_enters(&add_player_counters(you(), CounterKind::Energy, 2)),
        Ability::triggered(&AN_ARTIFACT_CREATURE_OF_YOURS).effect(&sequence(&[
            may_pay_cost(
                you(),
                Cost::of(
                    ManaCost::NONE,
                    &[CostPart::PayCounters(CounterKind::Energy, 1)],
                ),
            ),
            if_then(
                if_you_do(),
                &add_counter_of_choice(
                    that_card(),
                    &[
                        CounterKind::PlusOne,
                        CounterKind::FirstStrike,
                        CounterKind::Trample,
                    ],
                ),
            ),
        ])),
    ])
    .wordings(&[Wording::of(1).refers(&[(0, Reference::That(ReferenceNoun::Creature))])])
    .card();

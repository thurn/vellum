// Generated from the card store by `just card header`: notes go below the end marker.
//! Sickbay {5}
//! Artifact
//!
//! Whenever a creature you control enters, you gain 1 life.
//! At the beginning of combat on your turn, put X +1/+1 counters on target creature you control,
//! where X is one plus the amount of life you gained this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::Sickbay
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&gain_life(you(), 1)),
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .where_x()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&Effect::AddCounters {
                objects: target(),
                kind: CounterKind::PlusOne,
                count: Amount::Plus(
                    1,
                    &Amount::Tally(Players::You, Tally::LifeGained, Span::ThisTurn),
                ),
            }),
    ])
    .card();

// Generated from the card store by `just card header`: notes go below the end marker.
//! Cleopatra, Exiled Pharaoh {2}{B}{G}
//! Legendary Creature — Human Noble, 2/4
//!
//! Allies — At the beginning of your end step, put a +1/+1 counter on each of up to two other
//! target legendary creatures.
//! Betrayal — Whenever a legendary creature with counters on it dies, draw a card for each counter
//! on it. You lose 2 life.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Subject, TriggerEvent};

const LEGENDARY_CREATURE: Filter = Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Supertypes(Supertypes::LEGENDARY),
]);

const BETRAYED: Trigger = Trigger::of(
    TriggerEvent::Dies,
    Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Supertypes(Supertypes::LEGENDARY),
        Filter::WithCounter(None),
    ])),
);

pub static CARD: CardDef = Printed::CleopatraExiledPharaoh
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .target(
                &TargetSpec::up_to(2, TargetKind::Permanent, LEGENDARY_CREATURE).other(),
            )
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
        Ability::triggered(&BETRAYED).effect(&sequence(&[
            Effect::Draw {
                player: you(),
                count: Amount::AllCounters(&Objects::TriggeredOn),
            },
            lose_life(you(), 2),
        ])),
    ])
    .flavor_words(&[
        FlavorWord::new(0, "Allies"),
        FlavorWord::new(1, "Betrayal"),
    ])
    .card();

// Generated from the card store by `just card header`: notes go below the end marker.
//! The Reaper, King No More {2/B}{2/R}{2/G}
//! Legendary Artifact Creature — Scarecrow, 3/3
//!
//! When The Reaper enters, put a -1/-1 counter on each of up to two target creatures.
//! Whenever a creature an opponent controls with a -1/-1 counter on it dies, you may put that card
//! onto the battlefield under your control. Do this only once each turn.
// End of the generated card header.
// Provisional (proof, oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::EachOpponent),
        with_counter(CounterKind::MinusOne),
    ])),
);

pub static CARD: CardDef = Printed::TheReaperKingNoMore
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::up_to(
                2,
                TargetKind::Permanent,
                Filter::Types(Types::CREATURE),
            ))
            .effect(&add_counters(target(), CounterKind::MinusOne, 1)),
        Ability::triggered(&TRIGGER_0)
            .do_only_once_each_turn()
            .effect(&may(
                you(),
                &put_onto_battlefield(&onto_battlefield_under(
                    that_card_from_your_graveyard(),
                    you(),
                )),
            )),
    ])
    .wordings(&[Wording::of(1).says_put_onto().refers(&[
        (0, Reference::It),
        (1, Reference::That(ReferenceNoun::Card)),
    ])])
    .card();

// Generated from the card store by `just card header`: notes go below the end marker.
//! Okoye, Mighty and Adored {2}{G}{W}
//! Legendary Creature — Human Warrior Hero, 3/3
//!
//! When Okoye enters, you become the monarch.
//! At the beginning of combat on your turn, put a +1/+1 counter on target creature. Whenever that
//! creature attacks the monarch this turn, it gains double strike and trample until end of turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

pub static CARD: CardDef = Printed::OkoyeMightyAndAdored
    .abilities(&[
        when_enters(&become_monarch(you())),
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                add_counters(target(), CounterKind::PlusOne, 1),
                delay_with(2, target()),
            ])),
        // "That creature" is the one that got the counter.
        Ability::triggered(
            &const {
                Trigger::of(TriggerEvent::Attacks, Subject::Carried(Filter::Any))
                    .attacking(Players::Monarch)
                    .until(Duration::EndOfTurn)
            },
        )
        .effect(&modify(
            carried_object(),
            &[Modification::AddKeywords(
                Keywords::DOUBLE_STRIKE.union(Keywords::TRAMPLE),
            )],
            Duration::EndOfTurn,
        )),
    ])
    .card()
    .creating(&[&crate::designations::THE_MONARCH]);

// Generated from the card store by `just card header`: notes go below the end marker.
//! Sephiroth, Planet's Heir {4}{U}{B}
//! Legendary Creature — Human Avatar Soldier, 4/4
//!
//! Vigilance (Attacking doesn't cause this creature to tap.)
//! When Sephiroth enters, creatures your opponents control get -2/-2 until end of turn.
//! Whenever a creature an opponent controls dies, put a +1/+1 counter on Sephiroth.
// End of the generated card header.
// Provisional (unread 2dd5d5b40088, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::EachOpponent),
    ])),
);

pub static CARD: CardDef = Printed::SephirothPlanetsHeir
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        when_enters(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ])),
            &[Modification::ModifyPt(-2, -2)],
            Duration::EndOfTurn,
        )),
        Ability::triggered(&TRIGGER_0).effect(&add_counters(this(), CounterKind::PlusOne, 1)),
    ])
    .card();

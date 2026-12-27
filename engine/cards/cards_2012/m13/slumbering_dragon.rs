// Generated from the card store by `just card header`: notes go below the end marker.
//! Slumbering Dragon {R}
//! Creature — Dragon, 3/3
//!
//! Flying
//! This creature can't attack or block unless it has five or more +1/+1 counters on it.
//! Whenever a creature attacks you or a planeswalker you control, put a +1/+1 counter on this
//! creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Attacks,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::AttackingYouOrYourPlaneswalkers,
    ])),
);

pub static CARD: CardDef = Printed::SlumberingDragon
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::AttackOrBlock(Objects::This),
            when: When::Never,
        })
        .only_if(&Condition::Not(&Condition::Compare(
            Amount::Counters(Objects::This, CounterKind::PlusOne),
            Comparison::AtLeast,
            Amount::Fixed(5),
        ))),
        Ability::triggered(&TRIGGER_0).effect(&add_counters(this(), CounterKind::PlusOne, 1)),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It), (2, Reference::It)])])
    .card();

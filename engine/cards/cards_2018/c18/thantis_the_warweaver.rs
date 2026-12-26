// Generated from the card store by `just card header`: notes go below the end marker.
//! Thantis, the Warweaver {3}{B}{R}{G}
//! Legendary Creature — Spider, 5/5
//!
//! Reach, vigilance
//! All creatures attack each combat if able.
//! Whenever a creature attacks you or a planeswalker you control, put a +1/+1 counter on Thantis.
// End of the generated card header.
// Provisional (unread d42e7c389d0f, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Attacks,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::AttackingYouOrYourPlaneswalkers,
    ])),
);

pub static CARD: CardDef = Printed::ThantisTheWarweaver
    .keywords(Keywords::REACH.union(Keywords::VIGILANCE))
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::MustAttack(permanents(Filter::Types(Types::CREATURE))),
            when: When::AsUsual,
        }),
        Ability::triggered(&TRIGGER_0).effect(&add_counters(this(), CounterKind::PlusOne, 1)),
    ])
    .card();

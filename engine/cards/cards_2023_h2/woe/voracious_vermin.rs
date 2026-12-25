// Generated from the card store by `just card header`: notes go below the end marker.
//! Voracious Vermin {2}{B}
//! Creature — Rat, 2/1
//!
//! When this creature enters, create a 1/1 black Rat creature token with "This token can't block."
//! Whenever another creature you control dies, put a +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (unread 220d9ad64a7a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Voracious Vermin
static RAT: CardDef = Token::RatToken
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::Block(Objects::This),
        when: When::Never,
    })])
    .card();
const TRIGGER_1: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::VoraciousVermin
    .abilities(&[
        when_enters(&create_tokens(you(), &RAT, 1)),
        Ability::triggered(&TRIGGER_1).effect(&add_counters(this(), CounterKind::PlusOne, 1)),
    ])
    .card()
    .creating(&[&RAT]);

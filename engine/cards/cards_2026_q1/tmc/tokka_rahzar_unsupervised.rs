// Generated from the card store by `just card header`: notes go below the end marker.
//! Tokka & Rahzar, Unsupervised {2}{R}
//! Legendary Creature — Turtle Wolf Mutant, 3/3
//!
//! First strike
//! Whenever another nontoken creature you control leaves the battlefield, put a +1/+1 counter on
//! Tokka & Rahzar and create a Treasure token. This ability triggers only once each turn.
// End of the generated card header.
// Provisional (unread 9bc5259c5cc7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Leaves,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Not(&Filter::Token),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::TokkaRahzarUnsupervised
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .triggers_once_each_turn()
        .effect(&sequence(&[
            add_counters(this(), CounterKind::PlusOne, 1),
            create_tokens(you(), &TREASURE, 1),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card()
    .creating(&[&TREASURE]);

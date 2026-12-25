// Generated from the card store by `just card header`: notes go below the end marker.
//! Mikey & Leo, Chaos & Order {G/W}{G/W}
//! Legendary Creature — Mutant Ninja Turtle, 2/2
//!
//! Whenever you put a counter on a creature you control, draw a card. This ability triggers only
//! once each turn.
// End of the generated card header.
// Provisional (unread 6884180a9d9c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::counters_put(
    None,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
)
.whose(Players::You);

pub static CARD: CardDef = Printed::MikeyLeoChaosOrder
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .triggers_once_each_turn()
        .effect(&draw(you(), 1))])
    .card();

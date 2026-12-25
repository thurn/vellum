// Generated from the card store by `just card header`: notes go below the end marker.
//! Welcoming Vampire {2}{W}
//! Creature — Vampire, 2/3
//!
//! Flying
//! Whenever one or more other creatures you control with power 2 or less enter, draw a card. This
//! ability triggers only once each turn.
// End of the generated card header.
// Provisional (unread 14fd74d06126, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
        power_at_most(2),
    ])),
)
.batched();

pub static CARD: CardDef = Printed::WelcomingVampire
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .triggers_once_each_turn()
        .effect(&draw(you(), 1))])
    .card();

// Generated from the card store by `just card header`: notes go below the end marker.
//! Tocasia's Welcome {2}{W}
//! Enchantment
//!
//! Whenever one or more creatures you control with mana value 3 or less enter, draw a card. This
//! ability triggers only once each turn.
// End of the generated card header.
// Provisional (unread b04d6bf26e30, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
        mana_value_at_most(3),
    ])),
)
.batched();

pub static CARD: CardDef = Printed::TocasiasWelcome
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .triggers_once_each_turn()
        .effect(&draw(you(), 1))])
    .card();

// Generated from the card store by `just card header`: notes go below the end marker.
//! Bereavement {1}{B}
//! Enchantment
//!
//! Whenever a green creature dies, its controller discards a card.
// End of the generated card header.
// Provisional (unread 4fbf8e2bda60, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Colors(Colors::GREEN),
    ])),
);

pub static CARD: CardDef = Printed::Bereavement
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&discard(controller_of(that_card()), 1))])
    .card();

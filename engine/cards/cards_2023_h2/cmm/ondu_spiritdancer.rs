// Generated from the card store by `just card header`: notes go below the end marker.
//! Ondu Spiritdancer {4}{W}
//! Creature — Kor Cleric, 3/3
//!
//! Whenever an enchantment you control enters, you may create a token that's a copy of it. Do this
//! only once each turn.
// End of the generated card header.
// Provisional (unread ebef15326ea4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::ENCHANTMENT),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::OnduSpiritdancer
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .do_only_once_each_turn()
        .effect(&may(you(), &create_copy(you(), that_card())))])
    .card();

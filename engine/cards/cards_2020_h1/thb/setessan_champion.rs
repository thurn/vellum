// Generated from the card store by `just card header`: notes go below the end marker.
//! Setessan Champion {2}{G}
//! Creature — Human Warrior, 1/3
//!
//! Constellation — Whenever an enchantment you control enters, put a +1/+1 counter on this creature
//! and draw a card.
// End of the generated card header.
// Provisional (unread e111addf86ed, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::ENCHANTMENT),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::SetessanChampion
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&sequence(&[
        add_counters(this(), CounterKind::PlusOne, 1),
        draw(you(), 1),
    ]))])
    .flavor_words(&[FlavorWord::new(0, "Constellation")])
    .card();

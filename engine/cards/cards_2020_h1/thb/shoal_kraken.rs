// Generated from the card store by `just card header`: notes go below the end marker.
//! Shoal Kraken {4}{U}
//! Creature — Kraken, 3/5
//!
//! Constellation — Whenever an enchantment you control enters, you may draw a card. If you do,
//! discard a card.
// End of the generated card header.
// Provisional (unread 0b51caaa0e95, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::ENCHANTMENT),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::ShoalKraken
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&sequence(&[
        may(you(), &draw(you(), 1)),
        if_then(Condition::Did, &discard(you(), 1)),
    ]))])
    .flavor_words(&[FlavorWord::new(0, "Constellation")])
    .card();

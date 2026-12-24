// Generated from the card store by `just card header`: notes go below the end marker.
//! Fateful Discovery {3}{U}{U}
//! Enchantment
//!
//! Whenever an artifact you control enters, draw a card.
// End of the generated card header.
// Provisional (unread 5e2e13638ab2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::ARTIFACT),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::FatefulDiscovery
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&draw(you(), 1))])
    .card();

// Generated from the card store by `just card header`: notes go below the end marker.
//! Entity Tracker {2}{U}
//! Creature — Human Scout, 2/3
//!
//! Flash
//! Eerie — Whenever an enchantment you control enters and whenever you fully unlock a Room, draw a
//! card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

static EERIE: Trigger = Trigger::of(
    TriggerEvent::Enters,
    Subject::A(Filter::All(&[Filter::Types(Types::ENCHANTMENT), yours()])),
)
.also(&Trigger::fully_unlocks_room(Players::You));

pub static CARD: CardDef = Printed::EntityTracker
    .keywords(Keywords::FLASH)
    .abilities(&[Ability::triggered(&EERIE).effect(&draw(you(), 1))])
    .flavor_words(&[FlavorWord::new(0, "Eerie")])
    .card();

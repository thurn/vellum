// Generated from the card store by `just card header`: notes go below the end marker.
//! Balemurk Leech {1}{B}
//! Creature — Leech, 2/2
//!
//! Eerie — Whenever an enchantment you control enters and whenever you fully unlock a Room, each
//! opponent loses 1 life.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

static EERIE: Trigger = Trigger::of(
    TriggerEvent::Enters,
    Subject::A(Filter::All(&[Filter::Types(Types::ENCHANTMENT), yours()])),
)
.also(&Trigger::fully_unlocks_room(Players::You));

pub static CARD: CardDef = Printed::BalemurkLeech
    .abilities(&[Ability::triggered(&EERIE).effect(&lose_life(each_opponent(), 1))])
    .flavor_words(&[FlavorWord::new(0, "Eerie")])
    .card();

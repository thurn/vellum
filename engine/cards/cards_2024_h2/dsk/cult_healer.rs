// Generated from the card store by `just card header`: notes go below the end marker.
//! Cult Healer {2}{W}
//! Creature — Human Doctor, 3/3
//!
//! Eerie — Whenever an enchantment you control enters and whenever you fully unlock a Room, this
//! creature gains lifelink until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

static EERIE: Trigger = Trigger::of(
    TriggerEvent::Enters,
    Subject::A(Filter::All(&[Filter::Types(Types::ENCHANTMENT), yours()])),
)
.also(&Trigger::fully_unlocks_room(Players::You));

pub static CARD: CardDef = Printed::CultHealer
    .abilities(&[Ability::triggered(&EERIE).effect(&modify(
        this(),
        &[Modification::AddKeywords(Keywords::LIFELINK)],
        Duration::EndOfTurn,
    ))])
    .flavor_words(&[FlavorWord::new(0, "Eerie")])
    .card();

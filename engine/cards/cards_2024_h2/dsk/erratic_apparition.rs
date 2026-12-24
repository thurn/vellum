// Generated from the card store by `just card header`: notes go below the end marker.
//! Erratic Apparition {2}{U}
//! Creature — Spirit, 1/3
//!
//! Flying, vigilance
//! Eerie — Whenever an enchantment you control enters and whenever you fully unlock a Room, this
//! creature gets +1/+1 until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

static EERIE: Trigger = Trigger::of(
    TriggerEvent::Enters,
    Subject::A(Filter::All(&[Filter::Types(Types::ENCHANTMENT), yours()])),
)
.also(&Trigger::fully_unlocks_room(Players::You));

pub static CARD: CardDef = Printed::ErraticApparition
    .keywords(Keywords::FLYING.union(Keywords::VIGILANCE))
    .abilities(&[Ability::triggered(&EERIE).effect(&modify(
        this(),
        &[Modification::ModifyPt(1, 1)],
        Duration::EndOfTurn,
    ))])
    .flavor_words(&[FlavorWord::new(0, "Eerie")])
    .card();

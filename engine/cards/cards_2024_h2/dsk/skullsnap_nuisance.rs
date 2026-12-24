// Generated from the card store by `just card header`: notes go below the end marker.
//! Skullsnap Nuisance {U}{B}
//! Creature — Insect Skeleton, 1/4
//!
//! Flying
//! Eerie — Whenever an enchantment you control enters and whenever you fully unlock a Room, surveil
//! 1. (Look at the top card of your library. You may put it into your graveyard.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

static EERIE: Trigger = Trigger::of(
    TriggerEvent::Enters,
    Subject::A(Filter::All(&[Filter::Types(Types::ENCHANTMENT), yours()])),
)
.also(&Trigger::fully_unlocks_room(Players::You));

pub static CARD: CardDef = Printed::SkullsnapNuisance
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&EERIE).effect(&surveil(you(), 1))])
    .flavor_words(&[FlavorWord::new(0, "Eerie")])
    .card();

// Generated from the card store by `just card header`: notes go below the end marker.
//! Sek'Kuar, Deathkeeper {2}{B}{R}{G}
//! Legendary Creature — Orc Shaman, 4/3
//!
//! Whenever another nontoken creature you control dies, create a 3/1 black and red Graveborn
//! creature token with haste.
// End of the generated card header.
// Provisional (unread 819a7f4dda91, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Sek'Kuar, Deathkeeper
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Not(&Filter::Token),
        Filter::Whose(&Players::You),
    ])),
);
static GRAVEBORN: CardDef = Token::GravebornToken.keywords(Keywords::HASTE).card();

pub static CARD: CardDef = Printed::SekkuarDeathkeeper
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&create_tokens(you(), &GRAVEBORN, 1))])
    .card()
    .creating(&[&GRAVEBORN]);

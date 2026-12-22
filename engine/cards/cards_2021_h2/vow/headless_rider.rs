// Generated from the card store by `just card header`: notes go below the end marker.
//! Headless Rider {2}{B}
//! Creature — Zombie, 3/1
//!
//! Whenever this creature or another nontoken Zombie you control dies, create a 2/2 black Zombie
//! creature token.
// End of the generated card header.
// Phase draft fa1367e1b044: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Headless Rider
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Subtype(Subtype::Zombie),
        Filter::Not(&Filter::Token),
        Filter::Whose(&Players::You),
    ])),
);
static ZOMBIE: CardDef = Token::ZombieTokenB.card();

pub static CARD: CardDef = Printed::HeadlessRider
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&create_tokens(you(), &ZOMBIE, 1))])
    .card()
    .creating(&[&ZOMBIE]);

// Generated from the card store by `just card header`: notes go below the end marker.
//! Utvara Hellkite {6}{R}{R}
//! Creature — Dragon, 6/6
//!
//! Flying
//! Whenever a Dragon you control attacks, create a 6/6 red Dragon creature token with flying.
// End of the generated card header.
// Phase draft b08559ba4f3b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Utvara Hellkite
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Attacks,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Subtype(Subtype::Dragon),
        Filter::Whose(&Players::You),
    ])),
);
static DRAGON: CardDef = Token::DragonToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::UtvaraHellkite
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&create_tokens(you(), &DRAGON, 1))])
    .card()
    .creating(&[&DRAGON]);

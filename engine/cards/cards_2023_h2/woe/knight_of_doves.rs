// Generated from the card store by `just card header`: notes go below the end marker.
//! Knight of Doves {2}{W}
//! Creature — Human Knight, 1/3
//!
//! Whenever an enchantment you control is put into a graveyard from the battlefield, create a 1/1
//! white Bird creature token with flying.
// End of the generated card header.
// Phase draft c2550a1713b6: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Knight of Doves
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::ENCHANTMENT),
        Filter::Whose(&Players::You),
    ])),
);
static BIRD: CardDef = Token::BirdToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::KnightOfDoves
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&create_tokens(you(), &BIRD, 1))])
    .card()
    .creating(&[&BIRD]);

// Generated from the card store by `just card header`: notes go below the end marker.
//! Emeria Angel {2}{W}{W}
//! Creature — Angel, 3/3
//!
//! Flying
//! Landfall — Whenever a land you control enters, you may create a 1/1 white Bird creature token
//! with flying.
// End of the generated card header.
// Phase draft d41f9305e448: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Emeria Angel
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::You),
    ])),
);
static BIRD: CardDef = Token::BirdToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::EmeriaAngel
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .landfall()
        .effect(&may(you(), &create_tokens(you(), &BIRD, 1)))])
    .card()
    .creating(&[&BIRD]);

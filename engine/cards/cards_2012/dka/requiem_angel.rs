// Generated from the card store by `just card header`: notes go below the end marker.
//! Requiem Angel {5}{W}
//! Creature — Angel, 5/5
//!
//! Flying
//! Whenever another non-Spirit creature you control dies, create a 1/1 white Spirit creature token
//! with flying.
// End of the generated card header.
// Phase draft 38dc7397f74e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Requiem Angel
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Not(&Filter::Subtype(Subtype::Spirit)),
        Filter::Whose(&Players::You),
    ])),
);
static SPIRIT: CardDef = Token::SpiritTokenW.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::RequiemAngel
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&create_tokens(you(), &SPIRIT, 1))])
    .card()
    .creating(&[&SPIRIT]);

// Generated from the card store by `just card header`: notes go below the end marker.
//! Bishop of Wings {W}{W}
//! Creature — Human Cleric, 1/4
//!
//! Whenever an Angel you control enters, you gain 4 life.
//! Whenever an Angel you control dies, create a 1/1 white Spirit creature token with flying.
// End of the generated card header.
// Phase draft 42e5616e9fdf: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Bishop of Wings
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Subtype(Subtype::Angel),
        Filter::Whose(&Players::You),
    ])),
);
const TRIGGER_1: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Subtype(Subtype::Angel),
        Filter::Whose(&Players::You),
    ])),
);
static SPIRIT: CardDef = Token::SpiritToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::BishopOfWings
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&gain_life(you(), 4)),
        Ability::triggered(&TRIGGER_1).effect(&create_tokens(you(), &SPIRIT, 1)),
    ])
    .card()
    .creating(&[&SPIRIT]);

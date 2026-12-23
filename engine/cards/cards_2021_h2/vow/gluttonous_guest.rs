// Generated from the card store by `just card header`: notes go below the end marker.
//! Gluttonous Guest {2}{B}
//! Creature — Vampire, 1/4
//!
//! When this creature enters, create a Blood token. (It's an artifact with "{1}, {T}, Discard a
//! card, Sacrifice this token: Draw a card.")
//! Whenever you sacrifice a Blood token, you gain 1 life.
// End of the generated card header.
// Phase draft adc154d33f22: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use crate::tokens::BLOOD;
const TRIGGER_0: Trigger = Trigger::sacrifices(
    Players::You,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Subtype(Subtype::Blood),
        Filter::Token,
    ])),
);

pub static CARD: CardDef = Printed::GluttonousGuest
    .abilities(&[
        when_enters(&create_tokens(you(), &BLOOD, 1)),
        Ability::triggered(&TRIGGER_0).effect(&gain_life(you(), 1)),
    ])
    .card()
    .creating(&[&BLOOD]);

// Generated from the card store by `just card header`: notes go below the end marker.
//! Kalastria Healer {1}{B}
//! Creature — Vampire Cleric Ally, 1/2
//!
//! Rally — Whenever this creature or another Ally you control enters, each opponent loses 1 life
//! and you gain 1 life.
// End of the generated card header.
// Phase draft f1baa8c38bd4: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Subtype(Subtype::Ally),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::KalastriaHealer
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&sequence(&[
        lose_life(each_opponent(), 1),
        gain_life(you(), 1),
    ]))])
    .flavor_words(&[FlavorWord::new(0, "Rally")])
    .card();

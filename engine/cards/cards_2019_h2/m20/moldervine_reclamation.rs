// Generated from the card store by `just card header`: notes go below the end marker.
//! Moldervine Reclamation {3}{B}{G}
//! Enchantment
//!
//! Whenever a creature you control dies, you gain 1 life and draw a card.
// End of the generated card header.
// Phase draft 7fd7ff4a6f68: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::MoldervineReclamation
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&sequence(&[gain_life(you(), 1), draw(you(), 1)]))
    ])
    .card();

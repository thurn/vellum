// Generated from the card store by `just card header`: notes go below the end marker.
//! Catacomb Sifter {1}{B}{G}
//! Creature — Eldrazi Drone, 2/3
//!
//! Devoid (This card has no color.)
//! When this creature enters, create a 1/1 colorless Eldrazi Scion creature token. It has
//! "Sacrifice this token: Add {C}."
//! Whenever another creature you control dies, scry 1. (Look at the top card of your library. You
//! may put that card on the bottom.)
// End of the generated card header.
// Provisional (unread 89be21795037, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::ELDRAZI_SCION;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::CatacombSifter
    .keywords(Keywords::DEVOID)
    .abilities(&[
        when_enters(&create_tokens(you(), &ELDRAZI_SCION, 1)),
        Ability::triggered(&TRIGGER_0).effect(&scry(you(), 1)),
    ])
    .card()
    .creating(&[&ELDRAZI_SCION]);

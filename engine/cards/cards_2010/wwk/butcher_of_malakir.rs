// Generated from the card store by `just card header`: notes go below the end marker.
//! Butcher of Malakir {5}{B}{B}
//! Creature — Vampire Warrior, 5/4
//!
//! Flying
//! Whenever this creature or another creature you control dies, each opponent sacrifices a creature
//! of their choice.
// End of the generated card header.
// Phase draft 3d89481e0964: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::ButcherOfMalakir
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&sacrifice_chosen(
        each_opponent(),
        Filter::Types(Types::CREATURE),
        1,
    ))])
    .card();

// Generated from the card store by `just card header`: notes go below the end marker.
//! Soul of the Harvest {4}{G}{G}
//! Creature — Elemental, 6/6
//!
//! Trample
//! Whenever another nontoken creature you control enters, you may draw a card.
// End of the generated card header.
// Phase draft 19516137ee56: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Not(&Filter::Token),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::SoulOfTheHarvest
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&may(you(), &draw(you(), 1)))])
    .card();

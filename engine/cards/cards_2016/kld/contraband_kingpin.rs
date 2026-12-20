// Generated from the card store by `just card header`: notes go below the end marker.
//! Contraband Kingpin {U}{B}
//! Creature — Aetherborn Rogue, 1/4
//!
//! Lifelink
//! Whenever an artifact you control enters, scry 1.
// End of the generated card header.
// Phase draft b81785259d25: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::ARTIFACT),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::ContrabandKingpin
    .keywords(Keywords::LIFELINK)
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&scry(you(), 1))])
    .card();

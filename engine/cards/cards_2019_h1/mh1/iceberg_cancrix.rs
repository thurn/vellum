// Generated from the card store by `just card header`: notes go below the end marker.
//! Iceberg Cancrix {1}{U}
//! Snow Creature — Crab, 0/4
//!
//! Whenever another snow permanent you control enters, you may have target player mill two cards.
// End of the generated card header.
// Phase draft 87cade5c0cc2: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Whose(&Players::You),
        Filter::Supertypes(Supertypes::SNOW),
    ])),
);

pub static CARD: CardDef = Printed::IcebergCancrix
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .target(&TargetSpec::player())
        .effect(&may(you(), &mill(target_player(), 2)))])
    .card();

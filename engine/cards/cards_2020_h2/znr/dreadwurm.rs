// Generated from the card store by `just card header`: notes go below the end marker.
//! Dreadwurm {4}{B}
//! Creature — Wurm Horror, 5/4
//!
//! Landfall — Whenever a land you control enters, this creature gains indestructible until end of
//! turn. (Damage and effects that say "destroy" don't destroy it.)
// End of the generated card header.
// Phase draft 58ea4e81bf84: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::Dreadwurm
    .abilities(&[Ability::triggered(&TRIGGER_0).landfall().effect(&modify(
        this(),
        &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
        Duration::EndOfTurn,
    ))])
    .card();

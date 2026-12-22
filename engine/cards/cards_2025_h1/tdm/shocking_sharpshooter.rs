// Generated from the card store by `just card header`: notes go below the end marker.
//! Shocking Sharpshooter {1}{R}
//! Creature — Human Archer, 1/3
//!
//! Reach
//! Whenever another creature you control enters, this creature deals 1 damage to target opponent.
// End of the generated card header.
// Phase draft 5a227543ce85: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::ShockingSharpshooter
    .keywords(Keywords::REACH)
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .target(&TargetSpec::opponent())
        .effect(&deal_damage_to(target_player(), 1))])
    .card();

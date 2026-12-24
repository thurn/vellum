// Generated from the card store by `just card header`: notes go below the end marker.
//! Hedron Crab {U}
//! Creature — Crab, 0/2
//!
//! Landfall — Whenever a land you control enters, target player mills three cards. (They put the
//! top three cards of their library into their graveyard.)
// End of the generated card header.
// Phase draft bf90e5ff5514: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::HedronCrab
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .landfall()
        .target(&TargetSpec::player())
        .effect(&mill(target_player(), 3))])
    .card();

// Generated from the card store by `just card header`: notes go below the end marker.
//! Foundry Street Denizen {R}
//! Creature — Goblin Warrior, 1/1
//!
//! Whenever another red creature you control enters, this creature gets +1/+0 until end of turn.
// End of the generated card header.
// Phase draft c445d06c7bea: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
        Filter::Colors(Colors::RED),
    ])),
);

pub static CARD: CardDef = Printed::FoundryStreetDenizen
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&modify(
        this(),
        &[Modification::ModifyPt(1, 0)],
        Duration::EndOfTurn,
    ))])
    .card();

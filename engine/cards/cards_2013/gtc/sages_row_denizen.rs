// Generated from the card store by `just card header`: notes go below the end marker.
//! Sage's Row Denizen {2}{U}
//! Creature — Vedalken Wizard, 2/3
//!
//! Whenever another blue creature you control enters, target player mills two cards.
// End of the generated card header.
// Phase draft 215679be196f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
        Filter::Colors(Colors::BLUE),
    ])),
);

pub static CARD: CardDef = Printed::SagesRowDenizen
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .target(&TargetSpec::player())
        .effect(&mill(target_player(), 2))])
    .card();

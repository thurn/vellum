// Generated from the card store by `just card header`: notes go below the end marker.
//! Sultai Flayer {3}{G}
//! Creature — Snake Shaman, 3/4
//!
//! Whenever a creature you control with toughness 4 or greater dies, you gain 4 life.
// End of the generated card header.
// Phase draft 6f607022b483: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
        toughness_at_least(4),
    ])),
);

pub static CARD: CardDef = Printed::SultaiFlayer
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&gain_life(you(), 4))])
    .card();

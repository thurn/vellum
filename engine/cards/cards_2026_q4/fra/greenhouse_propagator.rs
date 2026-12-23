// Generated from the card store by `just card header`: notes go below the end marker.
//! Greenhouse Propagator {2}{G}
//! Creature — Cat Druid, 2/3
//!
//! Whenever another creature you control enters, you gain 1 life.
//! {T}: Add {G}.
// End of the generated card header.
// Phase draft 3e63a26564ce: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::GreenhousePropagator
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&gain_life(you(), 1)),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Green)),
    ])
    .card();

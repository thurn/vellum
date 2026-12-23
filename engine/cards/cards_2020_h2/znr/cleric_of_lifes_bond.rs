// Generated from the card store by `just card header`: notes go below the end marker.
//! Cleric of Life's Bond {W}{B}
//! Creature — Vampire Cleric, 2/2
//!
//! Whenever another Cleric you control enters, you gain 1 life.
//! Whenever you gain life for the first time each turn, put a +1/+1 counter on this creature.
// End of the generated card header.
// Phase draft 7fa9f0c1f9ce: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Subtype(Subtype::Cleric),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::ClericOfLifesBond
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&gain_life(you(), 1)),
        Ability::triggered(&Trigger::YOU_GAIN_LIFE)
            .first_time_each_turn()
            .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
    ])
    .card();

// Generated from the card store by `just card header`: notes go below the end marker.
//! Soultether Golem {2}
//! Artifact Creature — Golem, 3/3
//!
//! Vanishing 1 (This creature enters with a time counter on it. At the beginning of your upkeep,
//! remove a time counter from it. When the last is removed, sacrifice it.)
//! Whenever another creature you control enters, put a time counter on this creature.
// End of the generated card header.
// Provisional (unread 4b9accbbf453, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::SoultetherGolem
    .abilities(&[
        Ability::vanishing(1),
        Ability::vanishing_upkeep(),
        Ability::vanishing_sacrifice(),
        Ability::triggered(&TRIGGER_0).effect(&add_counters(this(), CounterKind::Time, 1)),
    ])
    .card();

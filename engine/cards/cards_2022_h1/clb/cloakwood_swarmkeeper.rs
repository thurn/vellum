// Generated from the card store by `just card header`: notes go below the end marker.
//! Cloakwood Swarmkeeper {G}
//! Creature — Elf Ranger, 1/1
//!
//! Gathered Swarm — Whenever one or more tokens you control enter, put a +1/+1 counter on this
//! creature.
// End of the generated card header.
// Provisional (unread 0d266afb6be9, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[Filter::Whose(&Players::You), Filter::Token])),
)
.batched();

pub static CARD: CardDef = Printed::CloakwoodSwarmkeeper
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&add_counters(
        this(),
        CounterKind::PlusOne,
        1,
    ))])
    .flavor_words(&[FlavorWord::new(0, "Gathered Swarm")])
    .card();

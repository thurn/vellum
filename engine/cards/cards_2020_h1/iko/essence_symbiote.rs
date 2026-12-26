// Generated from the card store by `just card header`: notes go below the end marker.
//! Essence Symbiote {1}{G}
//! Creature — Beast, 2/2
//!
//! Whenever a creature you control mutates, put a +1/+1 counter on that creature and you gain 2
//! life.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EssenceSymbiote
    .abilities(&[Ability::triggered(&Trigger::of(
        TriggerEvent::Mutates,
        vellum_card::Subject::A(creature_you_control()),
    ))
    .effect(&sequence(&[
        add_counters(Objects::TriggeredOn, CounterKind::PlusOne, 1),
        gain_life(you(), 2),
    ]))])
    .card();

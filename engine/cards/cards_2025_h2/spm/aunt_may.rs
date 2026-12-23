// Generated from the card store by `just card header`: notes go below the end marker.
//! Aunt May {W}
//! Legendary Creature — Human Citizen, 0/2
//!
//! Whenever another creature you control enters, you gain 1 life. If it's a Spider, put a +1/+1
//! counter on it.
// End of the generated card header.
// Provisional (proof, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Subject, TriggerEvent};

const ANOTHER_CREATURE_YOU_CONTROL_ENTERS: Trigger = Trigger::of(
    TriggerEvent::Enters,
    Subject::Another(creature_you_control()),
);

pub static CARD: CardDef = Printed::AuntMay
    .abilities(&[
        Ability::triggered(&ANOTHER_CREATURE_YOU_CONTROL_ENTERS).effect(&sequence(&[
            gain_life(you(), 1),
            if_then(
                Condition::Is(Objects::TriggeredOn, Filter::Subtype(Subtype::Spider)),
                &add_counters(Objects::TriggeredOn, CounterKind::PlusOne, 1),
            ),
        ])),
    ])
    .card();

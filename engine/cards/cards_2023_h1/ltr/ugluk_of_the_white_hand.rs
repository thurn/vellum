// Generated from the card store by `just card header`: notes go below the end marker.
//! Uglúk of the White Hand {2}{B}{R}
//! Legendary Creature — Orc Soldier, 3/3
//!
//! Whenever another creature you control dies, put a +1/+1 counter on Uglúk. If that creature was a
//! Goblin or Orc, put two +1/+1 counters on Uglúk instead.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Subject, TriggerEvent};

static ANOTHER: Trigger = Trigger::of(
    TriggerEvent::Dies,
    Subject::Another(Filter::All(&[creature(), Filter::Whose(&Players::You)])),
);

pub static CARD: CardDef = Printed::UglukOfTheWhiteHand
    .abilities(&[Ability::triggered(&ANOTHER).effect(&if_else(
        Condition::Is(
            Objects::TriggeredOn,
            Filter::AnyOf(&[
                Filter::Subtype(Subtype::Goblin),
                Filter::Subtype(Subtype::Orc),
            ]),
        ),
        &add_counters(this(), CounterKind::PlusOne, 2),
        &add_counters(this(), CounterKind::PlusOne, 1),
    ))])
    .card();

// Generated from the card store by `just card header`: notes go below the end marker.
//! Support Mission {2}{G}
//! Enchantment
//!
//! Whenever a creature you control enters, put a quest counter on this enchantment. Put a +1/+1
//! counter on that creature. If this enchantment has five or more quest counters on it, instead put
//! two +1/+1 counters on that creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Subject, TriggerEvent};

const YOUR_CREATURE: Trigger = Trigger::of(
    TriggerEvent::Enters,
    Subject::A(Filter::All(&[creature(), yours()])),
);

pub static CARD: CardDef = Printed::SupportMission
    .abilities(&[Ability::triggered(&YOUR_CREATURE).effect(&sequence(&[
        add_counters(this(), CounterKind::Quest, 1),
        if_else(
            Condition::Compare(
                Amount::Counters(Objects::This, CounterKind::Quest),
                Comparison::AtLeast,
                Amount::Fixed(5),
            ),
            &add_counters(Objects::TriggeredOn, CounterKind::PlusOne, 2),
            &add_counters(Objects::TriggeredOn, CounterKind::PlusOne, 1),
        ),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}

// Generated from the card store by `just card header`: notes go below the end marker.
//! Ordeal of Purphoros {1}{R}
//! Enchantment — Aura
//!
//! Enchant creature
//! Whenever enchanted creature attacks, put a +1/+1 counter on it. Then if it has three or more
//! +1/+1 counters on it, sacrifice this Aura.
//! When you sacrifice this Aura, it deals 3 damage to any target.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

pub static CARD: CardDef = Printed::OrdealOfPurphoros
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::triggered(&Trigger::of(TriggerEvent::Attacks, Subject::AttachedTo)).effect(
            &sequence(&[
                add_counters(Objects::TriggeredOn, CounterKind::PlusOne, 1),
                if_then(
                    Condition::Compare(
                        Amount::Counters(Objects::TriggeredOn, CounterKind::PlusOne),
                        Comparison::AtLeast,
                        Amount::Fixed(3),
                    ),
                    &sacrifice(this()),
                ),
            ]),
        ),
        Ability::triggered(&Trigger::sacrifices(Players::You, Subject::This))
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(3)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}

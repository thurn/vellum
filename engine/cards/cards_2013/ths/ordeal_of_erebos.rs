// Generated from the card store by `just card header`: notes go below the end marker.
//! Ordeal of Erebos {1}{B}
//! Enchantment — Aura
//!
//! Enchant creature
//! Whenever enchanted creature attacks, put a +1/+1 counter on it. Then if it has three or more
//! +1/+1 counters on it, sacrifice this Aura.
//! When you sacrifice this Aura, target player discards two cards.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

pub static CARD: CardDef = Printed::OrdealOfErebos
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
            .target(&TargetSpec::player())
            .effect(&discard(target_player(), 2)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}

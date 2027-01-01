// Generated from the card store by `just card header`: notes go below the end marker.
//! Delaying Shield {3}{W}
//! Enchantment
//!
//! If damage would be dealt to you, put that many delay counters on this enchantment instead.
//! At the beginning of your upkeep, remove all delay counters from this enchantment. For each delay
//! counter removed this way, you lose 1 life unless you pay {1}{W}.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DelayingShield
    .abilities(&[
        Ability::replacing(&Replacement::damage_as_counters_on_this(
            &DamageMatch {
                source: Filter::Any,
                to: Some(Recipients::Players(Players::You)),
                combat: None,
            },
            CounterKind::Delay,
        )),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            Effect::Counters(CounterEffect::RemoveCounters {
                objects: this(),
                kind: Some(CounterKind::Delay),
                count: Amount::Counters(this(), CounterKind::Delay),
                up_to: false,
            }),
            do_times(
                &Amount::ThatMany,
                &unless(&lose_life(you(), 1), you(), Cost::of(mana("{1}{W}"), &[])),
            ),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}

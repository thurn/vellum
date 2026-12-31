// Generated from the card store by `just card header`: notes go below the end marker.
//! Fasting {W}
//! Enchantment
//!
//! At the beginning of your upkeep, put a hunger counter on this enchantment. Then destroy this
//! enchantment if it has five or more hunger counters on it.
//! If you would begin your draw step, you may skip that step instead. If you do, you gain 2 life.
//! When you draw a card, destroy this enchantment.
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Fasting
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            add_counters(this(), CounterKind::Hunger, 1),
            if_then(
                Condition::Compare(
                    Amount::Counters(Objects::This, CounterKind::Hunger),
                    Comparison::AtLeast,
                    Amount::Fixed(5),
                ),
                &destroy(this()),
            ),
        ])),
        Ability::replacing(&const { Replacement::may_skip_draw_step(2) }),
        Ability::triggered(&const { Trigger::draws(Players::You) }).effect(&destroy(this())),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::StopThen]).refers(&[
        (1, Reference::Name),
        (2, Reference::It),
        (3, Reference::It),
    ])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}

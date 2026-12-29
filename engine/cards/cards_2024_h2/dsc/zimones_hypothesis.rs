// Generated from the card store by `just card header`: notes go below the end marker.
//! Zimone's Hypothesis {3}{U}{U}
//! Instant
//!
//! You may put a +1/+1 counter on a creature. Then choose odd or even. Return each creature with
//! power of the chosen quality to its owner's hand. (Zero is even.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ZimonesHypothesis
    .abilities(&[Ability::spell().effect(&sequence(&[
        may_choose(
            you(),
            permanents(creature()),
            Prompt::new(Purpose::Choose).most(1),
        ),
        add_counters(those(), CounterKind::PlusOne, 1),
        choose_value(you(), ChosenKind::Parity),
        return_to_hand(permanents(Filter::All(&[
            creature(),
            Filter::ChosenNumberIs(&[Stat::PowerParity]),
        ]))),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}

// Generated from the card store by `just card header`: notes go below the end marker.
//! Twinblade Paladin {3}{W}
//! Creature — Human Knight, 3/3
//!
//! Whenever you gain life, put a +1/+1 counter on this creature.
//! As long as you have 25 or more life, this creature has double strike. (It deals both
//! first-strike and regular combat damage.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TwinbladePaladin
    .abilities(&[
        Ability::triggered(&Trigger::YOU_GAIN_LIFE).effect(&add_counters(
            this(),
            CounterKind::PlusOne,
            1,
        )),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Life(Players::You),
                Comparison::AtLeast,
                Amount::Fixed(25),
            )),
            modifications: &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}

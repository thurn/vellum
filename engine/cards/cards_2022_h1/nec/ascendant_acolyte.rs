// Generated from the card store by `just card header`: notes go below the end marker.
//! Ascendant Acolyte {4}{G}
//! Creature — Human Monk, 1/1
//!
//! This creature enters with a +1/+1 counter on it for each +1/+1 counter among other creatures you
//! control.
//! At the beginning of your upkeep, double the number of +1/+1 counters on this creature.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AscendantAcolyte
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&double_counters(this(), CounterKind::PlusOne)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}

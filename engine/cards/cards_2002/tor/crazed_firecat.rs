// Generated from the card store by `just card header`: notes go below the end marker.
//! Crazed Firecat {5}{R}{R}
//! Creature — Elemental Cat, 4/4
//!
//! When this creature enters, flip a coin until you lose a flip. Put a +1/+1 counter on this
//! creature for each flip you won.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CrazedFirecat
    .abilities(&[Ability::triggered(&Trigger::ENTERS).effect(&sequence(&[
        Effect::Choice(ChoiceEffect::FlipUntilLoss),
        Effect::AddCounters {
            objects: this(),
            kind: CounterKind::PlusOne,
            count: Amount::ThatMany,
        },
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
